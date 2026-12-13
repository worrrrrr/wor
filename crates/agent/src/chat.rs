//! OpenAI-compatible chat types and the transport boundary.
//!
//! The request body is built here so the endpoint stays a detail of
//! [`OpenAiTransport`]. Tests implement [`Transport`] with a scripted fake and
//! never touch the network.

use std::future::Future;
use std::pin::Pin;

use serde_json::{Value, json};

use crate::{AgentError, Config};

/// A boxed future used by the object-safe transport and tool traits.
pub type BoxFuture<'a, T> = Pin<Box<dyn Future<Output = T> + Send + 'a>>;

/// Speaker of one chat message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Role {
    System,
    User,
    Assistant,
    Tool,
}

impl Role {
    /// Lowercase name used by the wire protocol.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::System => "system",
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::Tool => "tool",
        }
    }
}

/// A tool invocation requested by the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToolCall {
    /// Correlation id echoed back on the `tool` message.
    pub id: String,
    /// Registered tool name.
    pub name: String,
    /// Raw JSON arguments, as returned by the model.
    pub arguments: String,
}

/// One message in the conversation sent to the model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatMessage {
    pub role: Role,
    /// `None` for an assistant message that only carries tool calls.
    pub content: Option<String>,
    /// Tool calls requested by an assistant message.
    pub tool_calls: Vec<ToolCall>,
    /// Set on `Role::Tool` messages to answer one call.
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    /// A system instruction.
    pub fn system(content: impl Into<String>) -> Self {
        Self::plain(Role::System, content)
    }

    /// A user task.
    pub fn user(content: impl Into<String>) -> Self {
        Self::plain(Role::User, content)
    }

    /// A plain assistant reply.
    pub fn assistant(content: impl Into<String>) -> Self {
        Self::plain(Role::Assistant, content)
    }

    /// An assistant turn that asks for tools.
    pub fn assistant_tool_calls(content: Option<String>, tool_calls: Vec<ToolCall>) -> Self {
        Self {
            role: Role::Assistant,
            content: content.filter(|text| !text.trim().is_empty()),
            tool_calls,
            tool_call_id: None,
        }
    }

    /// The result of one tool call, fed back to the model.
    pub fn tool(call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self {
            role: Role::Tool,
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: Some(call_id.into()),
        }
    }

    fn plain(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: Some(content.into()),
            tool_calls: Vec::new(),
            tool_call_id: None,
        }
    }

    /// Wire form for `chat/completions`.
    pub fn to_json(&self) -> Value {
        let mut value = json!({
            "role": self.role.as_str(),
            "content": self.content,
        });
        if let Some(call_id) = &self.tool_call_id {
            value["tool_call_id"] = json!(call_id);
        }
        if !self.tool_calls.is_empty() {
            value["tool_calls"] = Value::Array(
                self.tool_calls
                    .iter()
                    .map(|call| {
                        json!({
                            "id": call.id,
                            "type": "function",
                            "function": {
                                "name": call.name,
                                "arguments": call.arguments,
                            },
                        })
                    })
                    .collect(),
            );
        }
        value
    }
}

/// Description of a tool advertised to the model.
#[derive(Debug, Clone, PartialEq)]
pub struct ToolSpec {
    pub name: String,
    pub description: String,
    /// JSON Schema object for the arguments.
    pub parameters: Value,
}

impl ToolSpec {
    /// Wire form for `tools`.
    pub fn to_json(&self) -> Value {
        json!({
            "type": "function",
            "function": {
                "name": self.name,
                "description": self.description,
                "parameters": self.parameters,
            },
        })
    }
}

/// One complete chat-completions request.
#[derive(Debug, Clone, PartialEq)]
pub struct ChatRequest {
    pub model: String,
    pub messages: Vec<ChatMessage>,
    pub tools: Vec<ToolSpec>,
}

impl ChatRequest {
    /// Wire body for `POST {base_url}/chat/completions`.
    pub fn to_json(&self) -> Value {
        json!({
            "model": self.model,
            "messages": self.messages.iter().map(ChatMessage::to_json).collect::<Vec<_>>(),
            // Always an array: compatible servers reject a missing or null
            // `tools` more often than they reject an empty one.
            "tools": self.tools.iter().map(ToolSpec::to_json).collect::<Vec<_>>(),
            "stream": false,
        })
    }
}

/// One complete model reply.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ChatResponse {
    /// Assistant text, when the model produced any.
    pub content: Option<String>,
    /// Tool calls, empty for a final answer.
    pub tool_calls: Vec<ToolCall>,
}

impl ChatResponse {
    /// A plain reply with no tool calls.
    pub fn text(content: impl Into<String>) -> Self {
        Self {
            content: Some(content.into()),
            tool_calls: Vec::new(),
        }
    }
}

/// Sends one request and returns the parsed reply.
///
/// Implementations must be usable from a shared reference because the agent
/// loop holds the transport for the whole run.
pub trait Transport: Send + Sync {
    /// Perform one completion round trip.
    fn complete<'a>(
        &'a self,
        request: &'a ChatRequest,
    ) -> BoxFuture<'a, Result<ChatResponse, AgentError>>;
}

/// Real transport over an OpenAI-compatible HTTP endpoint.
pub struct OpenAiTransport {
    client: reqwest::Client,
    endpoint: String,
    api_key: String,
}

impl OpenAiTransport {
    /// Build a transport for `config`.
    pub fn new(config: &Config) -> Self {
        Self {
            client: reqwest::Client::new(),
            endpoint: config.completions_url(),
            api_key: config.api_key.clone(),
        }
    }

    /// Endpoint this transport posts to.
    pub fn endpoint(&self) -> &str {
        &self.endpoint
    }
}

impl Transport for OpenAiTransport {
    fn complete<'a>(
        &'a self,
        request: &'a ChatRequest,
    ) -> BoxFuture<'a, Result<ChatResponse, AgentError>> {
        Box::pin(async move {
            let response = self
                .client
                .post(&self.endpoint)
                .bearer_auth(&self.api_key)
                .json(&request.to_json())
                .send()
                .await
                .map_err(|error| AgentError::Request(error.to_string()))?;
            let status = response.status();
            let body = response
                .text()
                .await
                .map_err(|error| AgentError::Request(error.to_string()))?;
            if !status.is_success() {
                return Err(AgentError::Response(format!(
                    "HTTP {status}: {}",
                    snippet(&body)
                )));
            }
            parse_response(&body)
        })
    }
}

/// Parse a non-streaming `chat/completions` body.
pub fn parse_response(body: &str) -> Result<ChatResponse, AgentError> {
    let value: Value = serde_json::from_str(body)
        .map_err(|error| AgentError::Response(format!("invalid JSON: {error}")))?;
    let message = value
        .get("choices")
        .and_then(|choices| choices.get(0))
        .and_then(|choice| choice.get("message"))
        .ok_or_else(|| AgentError::Response("missing choices[0].message".into()))?;

    let content = message
        .get("content")
        .and_then(Value::as_str)
        .filter(|text| !text.is_empty())
        .map(str::to_owned);

    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(Value::as_array) {
        for call in calls {
            let function = call
                .get("function")
                .ok_or_else(|| AgentError::Response("tool call without function".into()))?;
            let name = function
                .get("name")
                .and_then(Value::as_str)
                .ok_or_else(|| AgentError::Response("tool call without a name".into()))?;
            let id = call
                .get("id")
                .and_then(Value::as_str)
                .ok_or_else(|| AgentError::Response("tool call without an id".into()))?;
            let arguments = function
                .get("arguments")
                .and_then(Value::as_str)
                .unwrap_or("{}")
                .to_owned();
            tool_calls.push(ToolCall {
                id: id.to_owned(),
                name: name.to_owned(),
                arguments,
            });
        }
    }

    if content.is_none() && tool_calls.is_empty() {
        return Err(AgentError::Response(
            "assistant message has neither content nor tool calls".into(),
        ));
    }
    Ok(ChatResponse {
        content,
        tool_calls,
    })
}

fn snippet(body: &str) -> String {
    const LIMIT: usize = 300;
    let trimmed = body.trim();
    let snippet: String = trimmed.chars().take(LIMIT).collect();
    if trimmed.chars().count() > LIMIT {
        format!("{snippet}…")
    } else {
        snippet
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_body_has_stream_false_and_tools() {
        let request = ChatRequest {
            model: "m".into(),
            messages: vec![ChatMessage::system("s"), ChatMessage::user("u")],
            tools: vec![ToolSpec {
                name: "now".into(),
                description: "current time".into(),
                parameters: json!({"type": "object", "properties": {}}),
            }],
        };
        let body = request.to_json();
        assert_eq!(body["stream"], json!(false));
        assert_eq!(body["model"], json!("m"));
        assert_eq!(body["messages"][1]["role"], json!("user"));
        assert_eq!(body["tools"][0]["function"]["name"], json!("now"));
    }

    #[test]
    fn request_without_tools_sends_an_empty_array() {
        let request = ChatRequest {
            model: "m".into(),
            messages: vec![ChatMessage::user("u")],
            tools: Vec::new(),
        };
        assert_eq!(request.to_json()["tools"], json!([]));
    }

    #[test]
    fn tool_call_and_tool_reply_round_trip_through_wire_shape() {
        let call = ToolCall {
            id: "call_1".into(),
            name: "read_file".into(),
            arguments: "{\"path\":\"a.txt\"}".into(),
        };
        let assistant = ChatMessage::assistant_tool_calls(None, vec![call]);
        let json = assistant.to_json();
        assert_eq!(json["content"], Value::Null);
        assert_eq!(json["tool_calls"][0]["id"], json!("call_1"));
        assert_eq!(json["tool_calls"][0]["type"], json!("function"));
        assert_eq!(
            json["tool_calls"][0]["function"]["arguments"],
            json!("{\"path\":\"a.txt\"}")
        );

        let reply = ChatMessage::tool("call_1", "contents").to_json();
        assert_eq!(reply["role"], json!("tool"));
        assert_eq!(reply["tool_call_id"], json!("call_1"));
        assert!(reply.get("tool_calls").is_none());
    }

    #[test]
    fn parses_a_tool_call_response() {
        let body = r#"{
            "choices": [{
                "message": {
                    "role": "assistant",
                    "content": null,
                    "tool_calls": [{
                        "id": "call_9",
                        "type": "function",
                        "function": {"name": "now", "arguments": "{}"}
                    }]
                }
            }]
        }"#;
        let response = parse_response(body).unwrap();
        assert_eq!(response.content, None);
        assert_eq!(
            response.tool_calls,
            vec![ToolCall {
                id: "call_9".into(),
                name: "now".into(),
                arguments: "{}".into(),
            }]
        );
    }

    #[test]
    fn parses_a_plain_answer() {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":"hello"}}]}"#;
        let response = parse_response(body).unwrap();
        assert_eq!(response, ChatResponse::text("hello"));
    }

    #[test]
    fn rejects_bodies_without_a_message() {
        let error = parse_response(r#"{"choices":[]}"#).unwrap_err();
        assert!(matches!(error, AgentError::Response(_)));
        let error = parse_response("not json").unwrap_err();
        assert!(matches!(error, AgentError::Response(message) if message.contains("invalid JSON")));
    }

    #[test]
    fn rejects_an_empty_assistant_message() {
        let body = r#"{"choices":[{"message":{"role":"assistant","content":null}}]}"#;
        assert!(parse_response(body).is_err());
    }

    #[test]
    fn endpoint_is_derived_from_the_base_url() {
        let config = Config {
            base_url: "https://api.deepseek.com/v1/".into(),
            model: "m".into(),
            api_key: "k".into(),
            max_steps: 1,
        };
        let transport = OpenAiTransport::new(&config);
        assert_eq!(
            transport.endpoint(),
            "https://api.deepseek.com/v1/chat/completions"
        );
    }
}
