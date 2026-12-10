use std::sync::Arc;

use anyhow::{Context, Result, bail};
use wor_client::{AnthropicClient, AnthropicConfig, ChatClient, OpenAiClient, OpenAiConfig};

#[derive(Debug, Clone, Default)]
pub struct ProviderOptions {
    pub provider: String,
    pub model: Option<String>,
    pub base_url: Option<String>,
    pub api_key: Option<String>,
}

pub struct BuiltProvider {
    pub client: Arc<dyn ChatClient>,
    pub model: String,
}

pub fn build(options: &ProviderOptions) -> Result<BuiltProvider> {
    if options.provider == "anthropic" {
        let base = options
            .base_url
            .clone()
            .unwrap_or_else(|| "https://api.anthropic.com/v1".to_string());
        let model = options
            .model
            .clone()
            .unwrap_or_else(|| "claude-sonnet-4-5".to_string());
        let key = options
            .api_key
            .clone()
            .or_else(|| std::env::var("ANTHROPIC_API_KEY").ok())
            .context("missing ANTHROPIC_API_KEY or --api-key")?;
        let client = AnthropicClient::new(AnthropicConfig::new(base, key, model.clone()))?;
        return Ok(BuiltProvider { client: Arc::new(client), model });
    }

    let (default_base, default_model, key_env) = match options.provider.as_str() {
        "deepseek" => ("https://api.deepseek.com/v1", "deepseek-chat", "DEEPSEEK_API_KEY"),
        "openai" => ("https://api.openai.com/v1", "gpt-4o-mini", "OPENAI_API_KEY"),
        "ollama" => ("http://localhost:11434/v1", "qwen2.5-coder:7b", "OLLAMA_API_KEY"),
        "custom" => ("", "", "OPENAI_API_KEY"),
        other => bail!("unknown provider '{other}'"),
    };
    let base_url = options.base_url.clone().unwrap_or_else(|| default_base.to_string());
    let model = options.model.clone().unwrap_or_else(|| default_model.to_string());
    if base_url.is_empty() || model.is_empty() {
        bail!("--base-url and --model are required for custom providers");
    }
    let key = options
        .api_key
        .clone()
        .or_else(|| std::env::var(key_env).ok())
        .or_else(|| (options.provider == "ollama").then(|| "ollama".to_string()))
        .context(format!("missing API key (set {key_env} or --api-key)"))?;
    let client = OpenAiClient::new(OpenAiConfig::new(base_url, key, model.clone()))?;
    Ok(BuiltProvider { client: Arc::new(client), model })
}
