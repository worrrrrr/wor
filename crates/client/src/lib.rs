use std::collections::BTreeMap;
use std::io::{BufRead, BufReader};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use wor_core::ToolSpec;

pub mod anthropic;
pub use anthropic::{AnthropicClient, AnthropicConfig};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolCall {
    pub id: String,
    pub name: String,
    pub arguments: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessage {
    pub role: String,
    pub content: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_calls: Option<Vec<ToolCall>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tool_call_id: Option<String>,
}

impl ChatMessage {
    pub fn system(content: impl Into<String>) -> Self {
        Self { role: "system".into(), content: content.into(), tool_calls: None, tool_call_id: None }
    }
    pub fn user(content: impl Into<String>) -> Self {
        Self { role: "user".into(), content: content.into(), tool_calls: None, tool_call_id: None }
    }
    pub fn assistant(content: impl Into<String>) -> Self {
        Self { role: "assistant".into(), content: content.into(), tool_calls: None, tool_call_id: None }
    }
    pub fn assistant_tools(content: impl Into<String>, calls: Vec<ToolCall>) -> Self {
        Self { role: "assistant".into(), content: content.into(), tool_calls: Some(calls), tool_call_id: None }
    }
    pub fn tool_result(tool_call_id: impl Into<String>, content: impl Into<String>) -> Self {
        Self { role: "tool".into(), content: content.into(), tool_calls: None, tool_call_id: Some(tool_call_id.into()) }
    }
}

#[derive(Debug, Clone, Default)]
pub struct ChatResponse {
    pub content: String,
    pub tool_calls: Vec<ToolCall>,
}

pub trait ChatClient: Send + Sync {
    fn complete(&self, messages: &[ChatMessage]) -> Result<String>;
    fn complete_with_tools(
        &self,
        messages: &[ChatMessage],
        _tools: &[ToolSpec],
    ) -> Result<ChatResponse> {
        Ok(ChatResponse { content: self.complete(messages)?, tool_calls: Vec::new() })
    }
    fn supports_native_tools(&self) -> bool {
        false
    }

    fn stream(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
        on_delta: &mut dyn FnMut(&str),
    ) -> Result<ChatResponse> {
        let response = self.complete_with_tools(messages, tools)?;
        if !response.content.is_empty() {
            on_delta(&response.content);
        }
        Ok(response)
    }

    fn supports_streaming(&self) -> bool {
        false
    }
}

#[derive(Debug, Clone)]
pub struct OpenAiConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub temperature: f64,
    pub timeout_secs: u64,
    pub max_retries: u32,
}

impl OpenAiConfig {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            model: model.into(),
            temperature: 0.2,
            timeout_secs: 120,
            max_retries: 3,
        }
    }
}

pub fn chat_url(base_url: &str) -> String {
    format!("{}/chat/completions", base_url.trim_end_matches('/'))
}

fn message_value(message: &ChatMessage) -> Value {
    if message.role == "assistant" {
        if let Some(calls) = &message.tool_calls {
            return json!({
                "role": "assistant",
                "content": if message.content.is_empty() { Value::Null } else { json!(message.content) },
                "tool_calls": calls.iter().map(|call| json!({
                    "id": call.id,
                    "type": "function",
                    "function": {"name": call.name, "arguments": call.arguments}
                })).collect::<Vec<_>>()
            });
        }
    }
    if message.role == "tool" {
        return json!({
            "role": "tool",
            "tool_call_id": message.tool_call_id.clone().unwrap_or_default(),
            "content": message.content,
        });
    }
    json!({"role": message.role, "content": message.content})
}

pub fn request_body(config: &OpenAiConfig, messages: &[ChatMessage], tools: &[ToolSpec]) -> Value {
    let mut body = json!({
        "model": config.model,
        "messages": messages.iter().map(message_value).collect::<Vec<_>>(),
        "temperature": config.temperature,
    });
    if !tools.is_empty() {
        body["tools"] = json!(tools
            .iter()
            .map(|tool| json!({
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                }
            }))
            .collect::<Vec<_>>());
    }
    body
}

pub fn parse_chat_response(value: &Value) -> Result<ChatResponse> {
    let message = value
        .pointer("/choices/0/message")
        .ok_or_else(|| anyhow::anyhow!("response has no choices[0].message"))?;
    let content = message
        .get("content")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_string();
    let mut tool_calls = Vec::new();
    if let Some(calls) = message.get("tool_calls").and_then(|v| v.as_array()) {
        for call in calls {
            let id = call.get("id").and_then(|v| v.as_str()).unwrap_or("call").to_string();
            let function = call
                .get("function")
                .ok_or_else(|| anyhow::anyhow!("tool_call has no function"))?;
            let name = function
                .get("name")
                .and_then(|v| v.as_str())
                .ok_or_else(|| anyhow::anyhow!("tool_call has no name"))?
                .to_string();
            let arguments = function
                .get("arguments")
                .and_then(|v| v.as_str())
                .unwrap_or("{}")
                .to_string();
            tool_calls.push(ToolCall { id, name, arguments });
        }
    }
    Ok(ChatResponse { content, tool_calls })
}

pub struct OpenAiClient {
    config: OpenAiConfig,
    agent: ureq::Agent,
}

impl OpenAiClient {
    pub fn new(config: OpenAiConfig) -> Result<Self> {
        if config.api_key.trim().is_empty() {
            bail!("API key must not be empty");
        }
        let tls = ureq::native_tls::TlsConnector::new().context("cannot create TLS connector")?;
        let agent = ureq::AgentBuilder::new()
            .tls_connector(std::sync::Arc::new(tls))
            .timeout(Duration::from_secs(config.timeout_secs.max(1)))
            .build();
        Ok(Self { config, agent })
    }

    pub fn config(&self) -> &OpenAiConfig {
        &self.config
    }

    fn send_with_retry(&self, body: Value) -> Result<ureq::Response> {
        let url = chat_url(&self.config.base_url);
        let mut last = String::new();
        for attempt in 0..=self.config.max_retries {
            let request = self
                .agent
                .post(&url)
                .set("Authorization", &format!("Bearer {}", self.config.api_key))
                .set("Content-Type", "application/json");
            match request.send_json(body.clone()) {
                Ok(response) => return Ok(response),
                Err(ureq::Error::Status(code, response)) => {
                    let text = response.into_string().unwrap_or_default();
                    if (code == 429 || code >= 500) && attempt < self.config.max_retries {
                        last = format!("HTTP {code}: {}", text.trim());
                        std::thread::sleep(Duration::from_millis(200 * (1u64 << attempt)));
                        continue;
                    }
                    bail!("provider returned HTTP {code}: {}", text.trim());
                }
                Err(err) => {
                    if attempt < self.config.max_retries {
                        last = err.to_string();
                        std::thread::sleep(Duration::from_millis(200 * (1u64 << attempt)));
                        continue;
                    }
                    bail!("provider request failed: {err}");
                }
            }
        }
        bail!("provider request failed after retries: {last}")
    }

    fn post(&self, messages: &[ChatMessage], tools: &[ToolSpec]) -> Result<ChatResponse> {
        let body = request_body(&self.config, messages, tools);
        let response = self.send_with_retry(body)?;
        let value: Value = response.into_json().context("invalid JSON from chat provider")?;
        parse_chat_response(&value)
    }
}

impl ChatClient for OpenAiClient {
    fn complete(&self, messages: &[ChatMessage]) -> Result<String> {
        let response = self.post(messages, &[])?;
        if response.content.trim().is_empty() {
            bail!("provider response has no message content");
        }
        Ok(response.content.trim().to_string())
    }

    fn complete_with_tools(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
    ) -> Result<ChatResponse> {
        self.post(messages, tools)
    }

    fn supports_native_tools(&self) -> bool {
        true
    }

    fn supports_streaming(&self) -> bool {
        true
    }

    fn stream(
        &self,
        messages: &[ChatMessage],
        tools: &[ToolSpec],
        on_delta: &mut dyn FnMut(&str),
    ) -> Result<ChatResponse> {
        let mut body = request_body(&self.config, messages, tools);
        body["stream"] = Value::Bool(true);
        let response = self.send_with_retry(body)?;
        let reader = BufReader::new(response.into_reader());
        let mut content = String::new();
        let mut calls: BTreeMap<usize, (String, String, String)> = BTreeMap::new();

        for line in reader.lines() {
            let line = line?;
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
            let Ok(value) = serde_json::from_str::<Value>(data) else {
                continue;
            };
            let Some(delta) = value.pointer("/choices/0/delta") else {
                continue;
            };
            if let Some(text) = delta.get("content").and_then(|v| v.as_str()) {
                content.push_str(text);
                on_delta(text);
            }
            if let Some(items) = delta.get("tool_calls").and_then(|v| v.as_array()) {
                for item in items {
                    let index = item.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as usize;
                    let entry = calls.entry(index).or_default();
                    if let Some(id) = item.get("id").and_then(|v| v.as_str()) {
                        entry.0 = id.to_string();
                    }
                    if let Some(function) = item.get("function") {
                        if let Some(name) = function.get("name").and_then(|v| v.as_str()) {
                            entry.1 = name.to_string();
                        }
                        if let Some(args) = function.get("arguments").and_then(|v| v.as_str()) {
                            entry.2.push_str(args);
                        }
                    }
                }
            }
        }

        let tool_calls = calls
            .into_iter()
            .map(|(_, (id, name, arguments))| ToolCall { id, name, arguments })
            .collect();
        Ok(ChatResponse { content, tool_calls })
    }
}
