//! Configuration read from the environment.
//!
//! Defaults match the owner's existing tooling. The API key is required: a
//! missing key becomes [`AgentError::MissingApiKey`], never a panic.

use std::env;

use crate::AgentError;

/// Base URL used when `WOR_BASE_URL` is absent.
pub const DEFAULT_BASE_URL: &str = "https://api.deepseek.com/v1";
/// Model used when `WOR_MODEL` is absent.
pub const DEFAULT_MODEL: &str = "deepseek-flash";
/// Model calls allowed in one run when nothing overrides it.
pub const DEFAULT_MAX_STEPS: usize = 16;

/// Resolved settings for one agent run.
#[derive(Clone, PartialEq, Eq)]
pub struct Config {
    /// Root of the OpenAI-compatible API, without a trailing slash.
    pub base_url: String,
    /// Model name sent with every request.
    pub model: String,
    /// Bearer token for the endpoint.
    pub api_key: String,
    /// Hard cap on model calls in one run.
    pub max_steps: usize,
}

impl Config {
    /// Read `WOR_BASE_URL`, `WOR_MODEL`, and `WOR_API_KEY` from the process
    /// environment.
    pub fn from_env() -> Result<Self, AgentError> {
        Self::from_lookup(|name| env::var(name).ok())
    }

    /// Build the configuration from an arbitrary lookup.
    ///
    /// Tests read from a closure instead of mutating process environment:
    /// edition 2024 makes `env::set_var` unsafe and this crate forbids unsafe.
    pub fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Self, AgentError> {
        let api_key = lookup("WOR_API_KEY")
            .map(|key| key.trim().to_owned())
            .filter(|key| !key.is_empty())
            .ok_or(AgentError::MissingApiKey)?;
        Ok(Self {
            base_url: non_empty(lookup("WOR_BASE_URL")).unwrap_or_else(|| DEFAULT_BASE_URL.into()),
            model: non_empty(lookup("WOR_MODEL")).unwrap_or_else(|| DEFAULT_MODEL.into()),
            api_key,
            max_steps: DEFAULT_MAX_STEPS,
        })
    }

    /// Apply command-line overrides, rejecting blank or zero values.
    pub fn with_overrides(
        mut self,
        model: Option<String>,
        base_url: Option<String>,
        max_steps: Option<usize>,
    ) -> Result<Self, AgentError> {
        if let Some(model) = model {
            if model.trim().is_empty() {
                return Err(AgentError::Configuration("model must not be blank".into()));
            }
            self.model = model.trim().to_owned();
        }
        if let Some(base_url) = base_url {
            let base_url = base_url.trim().to_owned();
            if base_url.is_empty() {
                return Err(AgentError::Configuration(
                    "base URL must not be blank".into(),
                ));
            }
            self.base_url = base_url;
        }
        if let Some(max_steps) = max_steps {
            if max_steps == 0 {
                return Err(AgentError::Configuration(
                    "max steps must be at least 1".into(),
                ));
            }
            self.max_steps = max_steps;
        }
        Ok(self)
    }

    /// `POST` target for chat completions.
    pub fn completions_url(&self) -> String {
        format!("{}/chat/completions", self.base_url.trim_end_matches('/'))
    }
}

impl std::fmt::Debug for Config {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Config")
            .field("base_url", &self.base_url)
            .field("model", &self.model)
            .field("api_key", &"<redacted>")
            .field("max_steps", &self.max_steps)
            .finish()
    }
}

fn non_empty(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_owned())
        .filter(|value| !value.is_empty())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn no_env(_: &str) -> Option<String> {
        None
    }

    #[test]
    fn missing_api_key_is_a_clear_error() {
        let error = Config::from_lookup(no_env).unwrap_err();
        assert_eq!(error, AgentError::MissingApiKey);
        assert!(error.to_string().contains("WOR_API_KEY"));
        assert!(error.to_string().contains("not set"));
    }

    #[test]
    fn blank_api_key_counts_as_missing() {
        let error = Config::from_lookup(|name| (name == "WOR_API_KEY").then(|| "   ".into()));
        assert_eq!(error.unwrap_err(), AgentError::MissingApiKey);
    }

    #[test]
    fn defaults_match_the_owner_tooling() {
        let key = "test-key".to_string();
        let config =
            Config::from_lookup(|name| (name == "WOR_API_KEY").then(|| key.clone())).unwrap();
        assert_eq!(config.base_url, DEFAULT_BASE_URL);
        assert_eq!(config.model, DEFAULT_MODEL);
        assert_eq!(config.max_steps, DEFAULT_MAX_STEPS);
        assert_eq!(
            config.completions_url(),
            "https://api.deepseek.com/v1/chat/completions"
        );
    }

    #[test]
    fn environment_values_win_over_defaults() {
        let config = Config::from_lookup(|name| match name {
            "WOR_API_KEY" => Some("k\n".into()),
            "WOR_BASE_URL" => Some("http://127.0.0.1:11434/v1/".into()),
            "WOR_MODEL" => Some("local".into()),
            _ => None,
        })
        .unwrap();
        assert_eq!(config.api_key, "k");
        assert_eq!(config.base_url, "http://127.0.0.1:11434/v1/");
        assert_eq!(config.model, "local");
        assert_eq!(
            config.completions_url(),
            "http://127.0.0.1:11434/v1/chat/completions"
        );
    }

    #[test]
    fn overrides_replace_defaults_and_validate() {
        let config = Config::from_lookup(|name| (name == "WOR_API_KEY").then(|| "k".into()))
            .unwrap()
            .with_overrides(Some("m".into()), Some("http://x/v1/".into()), Some(3))
            .unwrap();
        assert_eq!(config.model, "m");
        assert_eq!(config.base_url, "http://x/v1/");
        assert_eq!(config.max_steps, 3);

        let base = Config::from_lookup(|name| (name == "WOR_API_KEY").then(|| "k".into())).unwrap();
        assert!(
            base.clone()
                .with_overrides(Some(" ".into()), None, None)
                .is_err()
        );
        assert!(
            base.clone()
                .with_overrides(None, Some(" ".into()), None)
                .is_err()
        );
        assert!(base.with_overrides(None, None, Some(0)).is_err());
    }

    #[test]
    fn debug_never_prints_the_api_key() {
        let config =
            Config::from_lookup(|name| (name == "WOR_API_KEY").then(|| "secret".into())).unwrap();
        let rendered = format!("{config:?}");
        assert!(!rendered.contains("secret"));
        assert!(rendered.contains("<redacted>"));
    }
}
