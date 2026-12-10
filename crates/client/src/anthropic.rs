use std::time::Duration;

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};

use crate::{ChatClient, ChatMessage};

#[derive(Debug, Clone)]
pub struct AnthropicConfig {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f64,
    pub timeout_secs: u64,
    pub max_retries: u32,
}

impl AnthropicConfig {
    pub fn new(base_url: impl Into<String>, api_key: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            base_url: base_url.into(),
            api_key: api_key.into(),
            model: model.into(),
            max_tokens: 4096,
            temperature: 0.2,
            timeout_secs: 120,
            max_retries: 3,
        }
    }
}

pub fn messages_url(base_url: &str) -> String {
    format!("{}/messages", base_url.trim_end_matches('/'))
}

pub fn request_body(config: &AnthropicConfig, messages: &[ChatMessage]) -> Value {
    let system = messages
        .iter()
        .filter(|m| m.role == "system")
        .map(|m| m.content.clone())
        .collect::<Vec<_>>()
        .join("\n");
    let msgs: Vec<Value> = messages
        .iter()
        .filter(|m| m.role != "system")
        .map(|m| json!({
            "role": if m.role == "assistant" { "assistant" } else { "user" },
            "content": m.content,
        }))
        .collect();
    let mut body = json!({
        "model": config.model,
        "max_tokens": config.max_tokens,
        "temperature": config.temperature,
        "messages": msgs,
    });
    if !system.is_empty() {
        body["system"] = json!(system);
    }
    body
}

pub fn parse_response(value: &Value) -> Result<String> {
    let blocks = value
        .get("content")
        .and_then(|v| v.as_array())
        .ok_or_else(|| anyhow::anyhow!("response has no content"))?;
    let text = blocks
        .iter()
        .filter_map(|block| {
            if block.get("type").and_then(|v| v.as_str()) == Some("text") {
                block.get("text").and_then(|v| v.as_str())
            } else {
                None
            }
        })
        .collect::<Vec<_>>()
        .join("");
    if text.trim().is_empty() {
        bail!("response has no text content");
    }
    Ok(text)
}

pub struct AnthropicClient {
    config: AnthropicConfig,
    agent: ureq::Agent,
}

impl AnthropicClient {
    pub fn new(config: AnthropicConfig) -> Result<Self> {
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

    pub fn config(&self) -> &AnthropicConfig {
        &self.config
    }
}

impl ChatClient for AnthropicClient {
    fn complete(&self, messages: &[ChatMessage]) -> Result<String> {
        let url = messages_url(&self.config.base_url);
        let body = request_body(&self.config, messages);
        let mut last = String::new();
        for attempt in 0..=self.config.max_retries {
            match self
                .agent
                .post(&url)
                .set("x-api-key", &self.config.api_key)
                .set("anthropic-version", "2023-06-01")
                .send_json(body.clone())
            {
                Ok(resp) => {
                    let value: Value = resp.into_json().context("invalid JSON from Anthropic")?;
                    return parse_response(&value);
                }
                Err(ureq::Error::Status(code, resp)) => {
                    let text = resp.into_string().unwrap_or_default();
                    if (code == 429 || code >= 500) && attempt < self.config.max_retries {
                        last = format!("HTTP {code}: {}", text.trim());
                        std::thread::sleep(Duration::from_millis(200 * (1u64 << attempt)));
                        continue;
                    }
                    bail!("Anthropic returned HTTP {code}: {}", text.trim());
                }
                Err(err) => {
                    if attempt < self.config.max_retries {
                        last = err.to_string();
                        std::thread::sleep(Duration::from_millis(200 * (1u64 << attempt)));
                        continue;
                    }
                    bail!("Anthropic request failed: {err}");
                }
            }
        }
        bail!("Anthropic request failed after retries: {last}")
    }
}
