//! HTTP boundary for the WOR workbench.
//!
//! Presentation only: every business operation delegates to `wor_app`.

use std::convert::Infallible;
use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;

use axum::extract::{DefaultBodyLimit, Path, Query, Request, State};
use axum::http::{HeaderName, HeaderValue, StatusCode, header};
use axum::middleware::{self, Next};
use axum::response::sse::{Event, KeepAlive, Sse};
use axum::response::{IntoResponse, Response};
use axum::routing::get;
use axum::{Json, Router};
use futures_util::Stream;
use serde::{Deserialize, Serialize};
use serde_json::json;
use tower_http::services::{ServeDir, ServeFile};
use tower_http::set_header::SetResponseHeaderLayer;
use uuid::Uuid;
use wor_app::{AppError, Workbench, create_provider};

mod config;
pub use config::{ConfigError, ServerConfig};
use wor_models::{
    Agent, AgentId, AppEvent, AppSettings, Conversation, ConversationId, Message, Role,
};

/// Shared server state.
#[derive(Clone)]
pub struct AppState {
    workbench: Arc<Workbench>,
    api_token: Option<Arc<str>>,
}

/// Build the API router around the shared workbench.
pub fn app(workbench: Arc<Workbench>) -> Router {
    app_with_web_and_token(workbench, default_web_dir(), None)
}

/// Build the router with an explicit static directory (used by tests).
pub fn app_with_web(workbench: Arc<Workbench>, web_dir: Option<PathBuf>) -> Router {
    app_with_web_and_token(workbench, web_dir, None)
}

/// Build the router with bearer-token authentication (used by tests).
pub fn app_with_token(workbench: Arc<Workbench>, token: Option<String>) -> Router {
    app_with_web_and_token(workbench, default_web_dir(), token)
}

/// Build the router from validated server configuration.
pub fn app_with_config(workbench: Arc<Workbench>, config: &ServerConfig) -> Router {
    app_with_web_and_token(workbench, config.web_dir.clone(), config.api_token.clone())
}

fn default_web_dir() -> Option<PathBuf> {
    std::env::var_os("WOR_WEB_DIR")
        .map(PathBuf::from)
        .or_else(|| {
            let default = PathBuf::from("apps/web/build");
            default.is_dir().then_some(default)
        })
}

fn app_with_web_and_token(
    workbench: Arc<Workbench>,
    web_dir: Option<PathBuf>,
    api_token: Option<String>,
) -> Router {
    let state = AppState {
        workbench,
        api_token: api_token.map(Arc::from),
    };
    let api = Router::new()
        .route("/api/health", get(health))
        .route("/api/ready", get(ready))
        .route("/api/agents", get(list_agents).post(create_agent))
        .route(
            "/api/agents/{id}",
            get(get_agent).patch(update_agent).delete(delete_agent),
        )
        .route(
            "/api/conversations",
            get(list_conversations).post(create_conversation),
        )
        .route(
            "/api/conversations/{id}",
            get(get_conversation)
                .patch(rename_conversation)
                .delete(delete_conversation),
        )
        .route(
            "/api/conversations/{id}/messages",
            get(list_messages).post(append_message),
        )
        .route(
            "/api/conversations/{id}/run",
            axum::routing::post(run_conversation),
        )
        .route("/api/conversations/{id}/events", get(conversation_events))
        .route("/api/settings", get(get_settings).put(update_settings))
        .with_state(state.clone());

    let api = if state.api_token.is_some() {
        api.layer(middleware::from_fn_with_state(state.clone(), require_auth))
    } else {
        api
    };

    let api = api
        .layer(DefaultBodyLimit::max(2 * 1024 * 1024))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_CONTENT_TYPE_OPTIONS,
            HeaderValue::from_static("nosniff"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            header::X_FRAME_OPTIONS,
            HeaderValue::from_static("DENY"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("referrer-policy"),
            HeaderValue::from_static("no-referrer"),
        ))
        .layer(SetResponseHeaderLayer::overriding(
            HeaderName::from_static("content-security-policy"),
            HeaderValue::from_static(
                "default-src 'self'; script-src 'self' 'unsafe-inline'; style-src 'self' 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; frame-ancestors 'none'; base-uri 'self'",
            ),
        ));

    match web_dir {
        Some(dir) if dir.join("index.html").is_file() => {
            let index = dir.join("index.html");
            api.fallback_service(ServeDir::new(dir).fallback(ServeFile::new(index)))
        }
        _ => api,
    }
}

async fn require_auth(State(state): State<AppState>, request: Request, next: Next) -> Response {
    if request.uri().path() == "/api/health" {
        return next.run(request).await;
    }
    let Some(expected) = state.api_token.as_deref() else {
        return next.run(request).await;
    };
    let authorized = request
        .headers()
        .get(header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .and_then(|value| value.strip_prefix("Bearer "))
        .is_some_and(|token| secure_eq(token, expected));
    if authorized {
        next.run(request).await
    } else {
        unauthorized()
    }
}

fn secure_eq(left: &str, right: &str) -> bool {
    let (left, right) = (left.as_bytes(), right.as_bytes());
    if left.len() != right.len() {
        return false;
    }
    let mut difference = 0u8;
    for (a, b) in left.iter().zip(right) {
        difference |= a ^ b;
    }
    difference == 0
}

fn unauthorized() -> Response {
    (
        StatusCode::UNAUTHORIZED,
        [(header::WWW_AUTHENTICATE, HeaderValue::from_static("Bearer"))],
        Json(ApiErrorBody {
            error: "missing or invalid bearer token".into(),
            kind: "unauthorized",
        }),
    )
        .into_response()
}

// ---------------------------------------------------------------- health

async fn health() -> Json<serde_json::Value> {
    Json(json!({ "status": "ok", "service": "wor-server" }))
}

async fn ready(State(state): State<AppState>) -> Result<Json<serde_json::Value>, ApiError> {
    db(&state, |workbench| workbench.settings()).await?;
    Ok(Json(json!({ "status": "ready" })))
}

// ---------------------------------------------------------------- agents

async fn list_agents(State(state): State<AppState>) -> Result<Json<Vec<Agent>>, ApiError> {
    Ok(Json(db(&state, |workbench| workbench.list_agents()).await?))
}

#[derive(Debug, Deserialize)]
struct CreateAgent {
    name: String,
    #[serde(default)]
    instructions: String,
}

async fn create_agent(
    State(state): State<AppState>,
    Json(body): Json<CreateAgent>,
) -> Result<(StatusCode, Json<Agent>), ApiError> {
    let agent = db(&state, move |workbench| {
        workbench.create_agent(&body.name, &body.instructions)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(agent)))
}

async fn get_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Agent>, ApiError> {
    let agent = db(&state, move |workbench| {
        workbench.get_agent(AgentId::from_uuid(id))
    })
    .await?;
    Ok(Json(agent))
}

#[derive(Debug, Deserialize)]
struct UpdateAgent {
    name: String,
    #[serde(default)]
    instructions: String,
}

async fn update_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<UpdateAgent>,
) -> Result<Json<Agent>, ApiError> {
    let agent = db(&state, move |workbench| {
        workbench.update_agent(AgentId::from_uuid(id), &body.name, &body.instructions)
    })
    .await?;
    Ok(Json(agent))
}

async fn delete_agent(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    db(&state, move |workbench| {
        workbench.delete_agent(AgentId::from_uuid(id))
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// ---------------------------------------------------------- conversations

#[derive(Debug, Deserialize)]
struct ListConversations {
    agent_id: Option<Uuid>,
}

async fn list_conversations(
    State(state): State<AppState>,
    Query(query): Query<ListConversations>,
) -> Result<Json<Vec<Conversation>>, ApiError> {
    let agent_id = query.agent_id.map(AgentId::from_uuid);
    Ok(Json(
        db(&state, move |workbench| {
            workbench.list_conversations(agent_id)
        })
        .await?,
    ))
}

#[derive(Debug, Deserialize)]
struct CreateConversation {
    agent_id: Uuid,
    title: String,
}

async fn create_conversation(
    State(state): State<AppState>,
    Json(body): Json<CreateConversation>,
) -> Result<(StatusCode, Json<Conversation>), ApiError> {
    let conversation = db(&state, move |workbench| {
        workbench.create_conversation(AgentId::from_uuid(body.agent_id), &body.title)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(conversation)))
}

async fn get_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Conversation>, ApiError> {
    let conversation = db(&state, move |workbench| {
        workbench.get_conversation(ConversationId::from_uuid(id))
    })
    .await?;
    Ok(Json(conversation))
}

#[derive(Debug, Deserialize)]
struct RenameConversation {
    title: String,
}

async fn rename_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<RenameConversation>,
) -> Result<Json<Conversation>, ApiError> {
    let conversation = db(&state, move |workbench| {
        workbench.rename_conversation(ConversationId::from_uuid(id), &body.title)
    })
    .await?;
    Ok(Json(conversation))
}

async fn delete_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, ApiError> {
    db(&state, move |workbench| {
        workbench.delete_conversation(ConversationId::from_uuid(id))
    })
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

// -------------------------------------------------------------- messages

async fn list_messages(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Vec<Message>>, ApiError> {
    let messages = db(&state, move |workbench| {
        workbench.list_messages(ConversationId::from_uuid(id))
    })
    .await?;
    Ok(Json(messages))
}

#[derive(Debug, Deserialize)]
struct AppendMessage {
    role: Role,
    content: String,
}

async fn append_message(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
    Json(body): Json<AppendMessage>,
) -> Result<(StatusCode, Json<Message>), ApiError> {
    let message = db(&state, move |workbench| {
        workbench.append_message(ConversationId::from_uuid(id), body.role, &body.content)
    })
    .await?;
    Ok((StatusCode::CREATED, Json(message)))
}

async fn run_conversation(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Message>, ApiError> {
    let workbench = Arc::clone(&state.workbench);
    let conversation_id = ConversationId::from_uuid(id);
    let echo_tool = std::env::var("WOR_ALLOW_ECHO_TOOL").as_deref() == Ok("1");
    let message = tokio::task::spawn_blocking(move || {
        let conversation = workbench.get_conversation(conversation_id)?;
        let settings = workbench.settings()?;
        let provider =
            create_provider(&settings).map_err(|error| AppError::Provider(error.to_string()))?;
        if echo_tool {
            let mut registry = wor_command::ToolRegistry::new();
            registry
                .register(wor_command::ToolDefinition::new(
                    "echo",
                    "Echo the provided text back",
                ))
                .map_err(|error| AppError::Tool(error.to_string()))?;
            let policy = wor_security::ToolPolicy::deny_all().allow("echo");
            let tools = vec![wor_app::ToolSpec {
                name: "echo".into(),
                description: "Echo the provided text back".into(),
                parameters: json!({
                    "type": "object",
                    "properties": { "text": { "type": "string" } },
                    "required": ["text"]
                }),
            }];
            let mut executor =
                |_: &wor_command::ToolDefinition, arguments: &str| -> Result<String, String> {
                    let value: serde_json::Value =
                        serde_json::from_str(arguments).map_err(|error| error.to_string())?;
                    Ok(value
                        .get("text")
                        .and_then(serde_json::Value::as_str)
                        .unwrap_or(arguments)
                        .to_string())
                };
            let mut runtime = wor_app::ToolRuntime {
                policy: &policy,
                registry: &registry,
                executor: &mut executor,
            };
            workbench.run_agent_with_tools(
                conversation.agent_id,
                conversation_id,
                provider.as_ref(),
                &tools,
                &mut runtime,
            )
        } else {
            workbench.run_agent(conversation.agent_id, conversation_id, provider.as_ref())
        }
    })
    .await
    .map_err(|error| ApiError::internal(error.to_string()))?
    .map_err(ApiError::from)?;
    Ok(Json(message))
}

// --------------------------------------------------------------- events

type EventStream = Pin<Box<dyn Stream<Item = Result<Event, Infallible>> + Send>>;

async fn conversation_events(
    State(state): State<AppState>,
    Path(id): Path<Uuid>,
) -> Sse<impl Stream<Item = Result<Event, Infallible>>> {
    Sse::new(event_stream(
        Arc::clone(&state.workbench),
        ConversationId::from_uuid(id),
    ))
    .keep_alive(KeepAlive::default())
}

fn event_stream(workbench: Arc<Workbench>, conversation_id: ConversationId) -> EventStream {
    let receiver = workbench.subscribe();
    let (sender, async_receiver) = tokio::sync::mpsc::channel::<AppEvent>(64);
    tokio::task::spawn_blocking(move || {
        while let Ok(event) = receiver.recv() {
            if conversation_of(&event) != Some(conversation_id) {
                continue;
            }
            if sender.blocking_send(event).is_err() {
                break;
            }
        }
    });
    Box::pin(futures_util::stream::unfold(
        async_receiver,
        |mut receiver| async move {
            let event = receiver.recv().await?;
            let data = serde_json::to_string(&event).unwrap_or_else(|_| "{}".to_string());
            let item = Ok(Event::default().event("app_event").data(data));
            Some((item, receiver))
        },
    ))
}

fn conversation_of(event: &AppEvent) -> Option<ConversationId> {
    match event {
        AppEvent::ConversationCreated { conversation }
        | AppEvent::ConversationUpdated { conversation } => Some(conversation.id),
        AppEvent::ConversationDeleted { conversation_id } => Some(*conversation_id),
        AppEvent::MessageAppended { message } => Some(message.conversation_id),
        AppEvent::AssistantDelta {
            conversation_id, ..
        } => Some(*conversation_id),
        AppEvent::AgentCreated { .. }
        | AppEvent::AgentUpdated { .. }
        | AppEvent::AgentDeleted { .. }
        | AppEvent::SettingsUpdated { .. } => None,
    }
}

// -------------------------------------------------------------- settings

async fn get_settings(State(state): State<AppState>) -> Result<Json<AppSettings>, ApiError> {
    Ok(Json(db(&state, |workbench| workbench.settings()).await?))
}

async fn update_settings(
    State(state): State<AppState>,
    Json(settings): Json<AppSettings>,
) -> Result<Json<AppSettings>, ApiError> {
    let stored = db(&state, move |workbench| {
        workbench.update_settings(&settings)
    })
    .await?;
    Ok(Json(stored))
}

// --------------------------------------------------------------- errors

async fn db<T, F>(state: &AppState, operation: F) -> Result<T, ApiError>
where
    T: Send + 'static,
    F: FnOnce(&Workbench) -> Result<T, AppError> + Send + 'static,
{
    let workbench = Arc::clone(&state.workbench);
    tokio::task::spawn_blocking(move || operation(&workbench))
        .await
        .map_err(|error| ApiError::internal(error.to_string()))?
        .map_err(ApiError::from)
}

#[derive(Debug, Serialize)]
struct ApiErrorBody {
    error: String,
    kind: &'static str,
}

#[derive(Debug)]
struct ApiError {
    status: StatusCode,
    kind: &'static str,
    message: String,
}

impl ApiError {
    fn internal(message: String) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            kind: "internal",
            message,
        }
    }
}

impl From<AppError> for ApiError {
    fn from(error: AppError) -> Self {
        let message = error.to_string();
        let (status, kind) = match error {
            AppError::NotFound { .. } => (StatusCode::NOT_FOUND, "not_found"),
            AppError::Validation(_) => (StatusCode::BAD_REQUEST, "validation"),
            AppError::PermissionDenied { .. } => (StatusCode::FORBIDDEN, "permission_denied"),
            AppError::Provider(_) => (StatusCode::BAD_GATEWAY, "provider"),
            AppError::Storage(_) | AppError::Tool(_) => {
                (StatusCode::INTERNAL_SERVER_ERROR, "internal")
            }
        };
        Self {
            status,
            kind,
            message,
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(ApiErrorBody {
                error: self.message,
                kind: self.kind,
            }),
        )
            .into_response()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Method, Request};
    use http_body_util::BodyExt;
    use serde_json::{Value, json};
    use tower::ServiceExt;

    fn test_app() -> Router {
        app(Arc::new(Workbench::in_memory().unwrap()))
    }

    async fn call(
        router: Router,
        method: Method,
        uri: &str,
        body: Option<Value>,
    ) -> (StatusCode, Value) {
        let builder = Request::builder().method(method).uri(uri);
        let request = match body {
            Some(body) => builder
                .header("content-type", "application/json")
                .body(Body::from(serde_json::to_vec(&body).unwrap()))
                .unwrap(),
            None => builder.body(Body::empty()).unwrap(),
        };
        let response = router.oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        let value = if bytes.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&bytes).unwrap()
        };
        (status, value)
    }

    #[tokio::test]
    async fn health_and_readiness_respond() {
        let router = test_app();
        let (status, body) = call(router.clone(), Method::GET, "/api/health", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ok");

        let (status, body) = call(router, Method::GET, "/api/ready", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["status"], "ready");
    }

    #[tokio::test]
    async fn agent_crud_round_trip() {
        let router = test_app();
        let (status, created) = call(
            router.clone(),
            Method::POST,
            "/api/agents",
            Some(json!({ "name": "Writer", "instructions": "Be concise" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let id = created["id"].as_str().unwrap();

        let (status, listed) = call(router.clone(), Method::GET, "/api/agents", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(listed.as_array().unwrap().len(), 1);

        let (status, fetched) = call(
            router.clone(),
            Method::GET,
            &format!("/api/agents/{id}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(fetched["name"], "Writer");

        let (status, updated) = call(
            router.clone(),
            Method::PATCH,
            &format!("/api/agents/{id}"),
            Some(json!({ "name": "Editor", "instructions": "Be precise" })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(updated["name"], "Editor");

        let (status, _) = call(
            router.clone(),
            Method::DELETE,
            &format!("/api/agents/{id}"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::NO_CONTENT);
        let (status, _) = call(router, Method::GET, &format!("/api/agents/{id}"), None).await;
        assert_eq!(status, StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn validation_errors_are_json_400() {
        let router = test_app();
        let (status, body) = call(
            router,
            Method::POST,
            "/api/agents",
            Some(json!({ "name": "   " })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(body["kind"], "validation");
    }

    #[tokio::test]
    async fn conversation_message_and_demo_run_flow() {
        let router = test_app();
        let (_, agent) = call(
            router.clone(),
            Method::POST,
            "/api/agents",
            Some(json!({ "name": "Assistant" })),
        )
        .await;
        let agent_id = agent["id"].as_str().unwrap();

        let (status, conversation) = call(
            router.clone(),
            Method::POST,
            "/api/conversations",
            Some(json!({ "agent_id": agent_id, "title": "First chat" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);
        let conversation_id = conversation["id"].as_str().unwrap();

        let (status, _) = call(
            router.clone(),
            Method::POST,
            &format!("/api/conversations/{conversation_id}/messages"),
            Some(json!({ "role": "user", "content": "hello" })),
        )
        .await;
        assert_eq!(status, StatusCode::CREATED);

        let (status, reply) = call(
            router.clone(),
            Method::POST,
            &format!("/api/conversations/{conversation_id}/run"),
            None,
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(reply["role"], "assistant");
        assert!(reply["content"].as_str().unwrap().starts_with("[demo]"));

        let (_, messages) = call(
            router,
            Method::GET,
            &format!("/api/conversations/{conversation_id}/messages"),
            None,
        )
        .await;
        assert_eq!(messages.as_array().unwrap().len(), 2);
    }

    #[tokio::test]
    async fn settings_default_and_update() {
        let router = test_app();
        let (status, body) = call(router.clone(), Method::GET, "/api/settings", None).await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(body["provider"]["kind"], "demo");

        let (status, stored) = call(
            router.clone(),
            Method::PUT,
            "/api/settings",
            Some(json!({
                "provider": {
                    "kind": "open_ai_compatible",
                    "base_url": "https://api.example.com/v1",
                    "model": "example-model"
                }
            })),
        )
        .await;
        assert_eq!(status, StatusCode::OK);
        assert_eq!(stored["provider"]["model"], "example-model");

        let (status, rejected) = call(
            router,
            Method::PUT,
            "/api/settings",
            Some(json!({ "provider": { "kind": "demo", "base_url": "ftp://bad" } })),
        )
        .await;
        assert_eq!(status, StatusCode::BAD_REQUEST);
        assert_eq!(rejected["kind"], "validation");
    }

    #[test]
    fn only_conversation_events_are_streamed() {
        let conversation_id = ConversationId::new();
        let conversation = Conversation {
            id: conversation_id,
            agent_id: AgentId::new(),
            title: "Chat".into(),
            created_at: 0,
            updated_at: 0,
        };
        assert_eq!(
            conversation_of(&AppEvent::ConversationCreated { conversation }),
            Some(conversation_id)
        );
        assert_eq!(
            conversation_of(&AppEvent::AgentDeleted {
                agent_id: AgentId::new()
            }),
            None
        );
    }

    async fn get_text(router: Router, uri: &str) -> (StatusCode, String) {
        let request = Request::builder().uri(uri).body(Body::empty()).unwrap();
        let response = router.oneshot(request).await.unwrap();
        let status = response.status();
        let bytes = response.into_body().collect().await.unwrap().to_bytes();
        (status, String::from_utf8_lossy(&bytes).to_string())
    }

    #[tokio::test]
    async fn serves_the_spa_fallback_without_shadowing_the_api() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let dir = std::env::temp_dir().join(format!("wor-web-{}-{stamp}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("index.html"),
            "<!doctype html><title>WORKBENCH_SPA</title>",
        )
        .unwrap();
        let router = app_with_web(Arc::new(Workbench::in_memory().unwrap()), Some(dir.clone()));

        let (status, body) = get_text(router.clone(), "/").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("WORKBENCH_SPA"));

        let (status, body) = get_text(router.clone(), "/agents/some-client/route").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("WORKBENCH_SPA"));

        let (status, body) = get_text(router, "/api/health").await;
        assert_eq!(status, StatusCode::OK);
        assert!(body.contains("\"status\":\"ok\""));

        let _ = std::fs::remove_dir_all(&dir);
    }

    async fn status_with_token(
        router: Router,
        method: Method,
        uri: &str,
        token: Option<&str>,
    ) -> StatusCode {
        let mut builder = Request::builder().method(method).uri(uri);
        if let Some(token) = token {
            builder = builder.header("authorization", format!("Bearer {token}"));
        }
        router
            .oneshot(builder.body(Body::empty()).unwrap())
            .await
            .unwrap()
            .status()
    }

    #[tokio::test]
    async fn bearer_auth_protects_api_but_not_health() {
        let token = "0123456789abcdef";
        let router = app_with_token(
            Arc::new(Workbench::in_memory().unwrap()),
            Some(token.into()),
        );
        assert_eq!(
            status_with_token(router.clone(), Method::GET, "/api/agents", None).await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            status_with_token(
                router.clone(),
                Method::GET,
                "/api/agents",
                Some("wrong-token")
            )
            .await,
            StatusCode::UNAUTHORIZED
        );
        assert_eq!(
            status_with_token(router.clone(), Method::GET, "/api/agents", Some(token)).await,
            StatusCode::OK
        );
        assert_eq!(
            status_with_token(router, Method::GET, "/api/health", None).await,
            StatusCode::OK
        );
    }

    #[tokio::test]
    async fn responses_carry_security_headers() {
        let router = test_app();
        let request = Request::builder()
            .uri("/api/health")
            .body(Body::empty())
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.headers()["x-content-type-options"], "nosniff");
        assert_eq!(response.headers()["x-frame-options"], "DENY");
        assert!(
            response.headers()["content-security-policy"]
                .to_str()
                .unwrap()
                .contains("frame-ancestors 'none'")
        );
    }

    #[tokio::test]
    async fn rejects_oversized_request_bodies() {
        let router = test_app();
        let huge = "x".repeat(3 * 1024 * 1024);
        let body = serde_json::to_vec(&serde_json::json!({ "name": huge })).unwrap();
        let request = Request::builder()
            .method(Method::POST)
            .uri("/api/agents")
            .header("content-type", "application/json")
            .body(Body::from(body))
            .unwrap();
        let response = router.oneshot(request).await.unwrap();
        assert_eq!(response.status(), StatusCode::PAYLOAD_TOO_LARGE);
    }
}
