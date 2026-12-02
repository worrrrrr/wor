//! Model provider abstraction and adapters.

use std::env;
use std::io::{BufRead, BufReader};

use serde_json::{Value, json};
use wor_models::{AppSettings, ProviderKind, Role};

/// Failure raised while configuring or calling a provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderError {
    /// Settings or environment are incomplete.
    Configuration(String),
    /// The request could not be sent.
    Request(String),
    /// The provider returned an unusable response.
    Response(String),
    /// The caller asked to stop consuming the stream.
    Cancelled,
}

impl std::fmt::Display for ProviderError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Configuration(message) => write!(f, "provider configuration: {message}"),
            Self::Request(message) => write!(f, "provider request failed: {message}"),
            Self::Response(message) => write!(f, "provider response rejected: {message}"),
            Self::Cancelled => write!(f, "provider stream cancelled"),
        }
    }
}

impl std::error::Error for ProviderError {}

/// One message sent to a provider.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: Role,
    pub content: String,
    /// Set for `Role::Tool` messages replying to a tool call.
    pub tool_call_id: Option<String>,
    /// Tool calls requested by the assistant, when replaying a tool loop.
    pub tool_calls: Vec<ToolCall>,
}

/// Description of a tool the model may call.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    pub parameters: serde_json::Value,
}

/// A tool invocation requested by the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

/// A complete provider request.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatRequest {
    pub model: Option<String>,
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSpec>,
}

/// Incremental provider output.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProviderEvent {
    /// A piece of the response text.
    Delta(String),
    /// Tool calls requested by the model.
    ToolCalls(Vec<ToolCall>),
    /// The complete response text.
    Completed(String),
}

/// A streaming chat provider.
///
/// `emit` returns `false` when the caller wants to cancel; the provider should
/// stop and return [`ProviderError::Cancelled`].
pub trait ChatProvider: Send {
    /// Stable provider name for diagnostics.
    fn name(&self) -> &'static str;

    /// Whether this provider produces labelled demo output.
    fn is_demo(&self) -> bool {
        false
    }

    /// Stream one completion.
    fn stream(
        &self,
        request: &ChatRequest,
        emit: &mut dyn FnMut(ProviderEvent) -> bool,
    ) -> Result<(), ProviderError>;
}

/// Deterministic provider used for development and tests.
///
/// Every response starts with `[demo]` so it can never be mistaken for a real
/// model answer.
#[derive(Debug, Default)]
pub struct DemoProvider;

impl ChatProvider for DemoProvider {
    fn name(&self) -> &'static str {
        "demo"
    }

    fn is_demo(&self) -> bool {
        true
    }

    fn stream(
        &self,
        request: &ChatRequest,
        emit: &mut dyn FnMut(ProviderEvent) -> bool,
    ) -> Result<(), ProviderError> {
        let prompt = request
            .messages
            .iter()
            .rev()
            .find(|message| message.role == Role::User)
            .map(|message| message.content.trim())
            .unwrap_or("(no user message)");
        let reply = format!("[demo] Received: {prompt}");
        if !emit(ProviderEvent::Delta(reply.clone())) {
            return Err(ProviderError::Cancelled);
        }
        if !emit(ProviderEvent::Completed(reply)) {
            return Err(ProviderError::Cancelled);
        }
        Ok(())
    }
}

/// OpenAI chat-completions compatible provider.
pub struct OpenAiProvider {
    base_url: String,
    model: String,
    api_key: Option<String>,
}

impl OpenAiProvider {
    /// Build a provider that talks to any OpenAI-compatible endpoint.
    ///
    /// `api_key` is optional so local servers such as Ollama can be used
    /// without credentials. Remote endpoints usually require one.
    pub fn new(base_url: String, model: String, api_key: Option<String>) -> Self {
        Self {
            base_url,
            model,
            api_key,
        }
    }

    fn endpoint(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}

impl ChatProvider for OpenAiProvider {
    fn name(&self) -> &'static str {
        "open_ai_compatible"
    }

    fn stream(
        &self,
        request: &ChatRequest,
        emit: &mut dyn FnMut(ProviderEvent) -> bool,
    ) -> Result<(), ProviderError> {
        let messages: Vec<Value> = request
            .messages
            .iter()
            .map(|message| {
                let mut value = json!({
                    "role": match message.role {
                        Role::User => "user",
                        Role::Assistant => "assistant",
                        Role::System => "system",
                        Role::Tool => "tool",
                    },
                    "content": message.content,
                });
                if let Some(tool_call_id) = &message.tool_call_id {
                    value["tool_call_id"] = json!(tool_call_id);
                }
                if !message.tool_calls.is_empty() {
                    value["tool_calls"] = json!(
                        message
                            .tool_calls
                            .iter()
                            .map(|call| json!({
                                "id": call.id,
                                "type": "function",
                                "function": {
                                    "name": call.name,
                                    "arguments": call.arguments,
                                },
                            }))
                            .collect::<Vec<_>>()
                    );
                }
                value
            })
            .collect();
        let mut body = json!({
            "model": request.model.as_deref().unwrap_or(&self.model),
            "messages": messages,
            "stream": true,
        });
        if !request.tools.is_empty() {
            body["tools"] = json!(
                request
                    .tools
                    .iter()
                    .map(|tool| json!({
                        "type": "function",
                        "function": {
                            "name": tool.name,
                            "description": tool.description,
                            "parameters": tool.parameters,
                        },
                    }))
                    .collect::<Vec<_>>()
            );
        }

        let request = reqwest::blocking::Client::new()
            .post(self.endpoint())
            .json(&body);
        let request = match &self.api_key {
            Some(api_key) => request.bearer_auth(api_key),
            None => request,
        };
        let response = request
            .send()
            .map_err(|error| ProviderError::Request(error.to_string()))?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().unwrap_or_default();
            let snippet: String = body.chars().take(300).collect();
            return Err(ProviderError::Response(format!("HTTP {status}: {snippet}")));
        }

        let mut complete = String::new();
        let mut calls: Vec<ToolCall> = Vec::new();
        for line in BufReader::new(response).lines() {
            let line = line.map_err(|error| ProviderError::Request(error.to_string()))?;
            let Some(data) = line.strip_prefix("data:") else {
                continue;
            };
            let data = data.trim();
            if data.is_empty() {
                continue;
            }
            if data == "[DONE]" {
                break;
            }
            let value: Value = serde_json::from_str(data)
                .map_err(|error| ProviderError::Response(error.to_string()))?;
            let Some(delta) = value
                .get("choices")
                .and_then(|choices| choices.get(0))
                .and_then(|choice| choice.get("delta"))
            else {
                continue;
            };
            if let Some(text) = delta.get("content").and_then(Value::as_str) {
                complete.push_str(text);
                if !emit(ProviderEvent::Delta(text.to_string())) {
                    return Err(ProviderError::Cancelled);
                }
            }
            if let Some(items) = delta.get("tool_calls").and_then(Value::as_array) {
                for item in items {
                    let index = item
                        .get("index")
                        .and_then(Value::as_u64)
                        .unwrap_or(calls.len() as u64) as usize;
                    while calls.len() <= index {
                        calls.push(ToolCall {
                            id: String::new(),
                            name: String::new(),
                            arguments: String::new(),
                        });
                    }
                    if let Some(id) = item.get("id").and_then(Value::as_str) {
                        calls[index].id = id.to_string();
                    }
                    if let Some(function) = item.get("function") {
                        if let Some(name) = function.get("name").and_then(Value::as_str) {
                            calls[index].name = name.to_string();
                        }
                        if let Some(arguments) = function.get("arguments").and_then(Value::as_str) {
                            calls[index].arguments.push_str(arguments);
                        }
                    }
                }
            }
        }
        if calls.is_empty() {
            if !emit(ProviderEvent::Completed(complete)) {
                return Err(ProviderError::Cancelled);
            }
        } else if !emit(ProviderEvent::ToolCalls(calls)) {
            return Err(ProviderError::Cancelled);
        }
        Ok(())
    }
}

/// Build the provider selected by the current settings.
pub fn create_provider(settings: &AppSettings) -> Result<Box<dyn ChatProvider>, ProviderError> {
    match settings.provider.kind {
        ProviderKind::Demo => Ok(Box::new(DemoProvider)),
        ProviderKind::OpenAiCompatible => {
            let base_url = settings
                .provider
                .base_url
                .clone()
                .ok_or_else(|| ProviderError::Configuration("base URL is required".into()))?;
            let model = settings
                .provider
                .model
                .clone()
                .ok_or_else(|| ProviderError::Configuration("model name is required".into()))?;
            let api_key = env::var("WOR_API_KEY")
                .ok()
                .map(|key| key.trim().to_string())
                .filter(|key| !key.is_empty());
            Ok(Box::new(OpenAiProvider::new(base_url, model, api_key)))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(text: &str) -> ChatRequest {
        ChatRequest {
            model: None,
            messages: vec![ChatMessage {
                role: Role::User,
                content: text.into(),
                tool_call_id: None,
                tool_calls: Vec::new(),
            }],
            tools: Vec::new(),
        }
    }

    #[test]
    fn demo_provider_is_deterministic_and_labelled() {
        let provider = DemoProvider;
        assert!(provider.is_demo());
        let mut events = Vec::new();
        provider
            .stream(&request("hello"), &mut |event| {
                events.push(event);
                true
            })
            .unwrap();
        assert_eq!(
            events,
            vec![
                ProviderEvent::Delta("[demo] Received: hello".into()),
                ProviderEvent::Completed("[demo] Received: hello".into()),
            ]
        );

        let mut second = Vec::new();
        provider
            .stream(&request("hello"), &mut |event| {
                second.push(event);
                true
            })
            .unwrap();
        assert_eq!(events, second);
    }

    #[test]
    fn demo_provider_honours_cancellation() {
        let error = DemoProvider
            .stream(&request("hello"), &mut |_| false)
            .unwrap_err();
        assert_eq!(error, ProviderError::Cancelled);
    }

    #[test]
    fn openai_configuration_requires_endpoint_and_model() {
        let mut settings = AppSettings::default();
        settings.provider.kind = ProviderKind::OpenAiCompatible;
        assert!(matches!(
            create_provider(&settings),
            Err(ProviderError::Configuration(_))
        ));

        settings.provider.base_url = Some("https://api.example.com/v1".into());
        assert!(matches!(
            create_provider(&settings),
            Err(ProviderError::Configuration(_))
        ));
    }

    #[test]
    fn openai_configuration_accepts_local_endpoints_without_a_key() {
        let mut settings = AppSettings::default();
        settings.provider.kind = ProviderKind::OpenAiCompatible;
        settings.provider.base_url = Some("http://127.0.0.1:11434/v1".into());
        settings.provider.model = Some("lfm3:1.7b".into());

        let provider = create_provider(&settings).unwrap();
        assert_eq!(provider.name(), "open_ai_compatible");
        assert!(!provider.is_demo());
    }

    #[test]
    fn demo_provider_is_selected_by_default() {
        let provider = create_provider(&AppSettings::default()).unwrap();
        assert!(provider.is_demo());
        assert_eq!(provider.name(), "demo");
    }
}
