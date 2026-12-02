//! Validated server configuration from the environment.

use std::path::PathBuf;

/// Runtime configuration for the HTTP server.
#[derive(Debug, Clone)]
pub struct ServerConfig {
    pub address: String,
    pub database_path: PathBuf,
    pub web_dir: Option<PathBuf>,
    pub api_token: Option<String>,
}

/// Invalid configuration that must stop the server from starting.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ConfigError(pub String);

impl std::fmt::Display for ConfigError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "invalid configuration: {}", self.0)
    }
}

impl std::error::Error for ConfigError {}

impl ServerConfig {
    /// Read and validate configuration from the process environment.
    pub fn from_env() -> Result<Self, ConfigError> {
        Self::new(
            std::env::var("WOR_ADDR").unwrap_or_else(|_| "127.0.0.1:8787".into()),
            PathBuf::from(std::env::var("WOR_DB_PATH").unwrap_or_else(|_| "wor.sqlite3".into())),
            std::env::var_os("WOR_WEB_DIR").map(PathBuf::from),
            std::env::var("WOR_API_TOKEN").ok(),
        )
    }

    /// Validate explicit values. Kept separate from `from_env` for tests.
    pub fn new(
        address: String,
        database_path: PathBuf,
        web_dir: Option<PathBuf>,
        api_token: Option<String>,
    ) -> Result<Self, ConfigError> {
        if address.trim().is_empty() {
            return Err(ConfigError("WOR_ADDR must not be empty".into()));
        }
        let api_token = api_token
            .map(|token| token.trim().to_string())
            .filter(|token| !token.is_empty());
        if let Some(token) = &api_token
            && token.len() < 16
        {
            return Err(ConfigError(
                "WOR_API_TOKEN must be at least 16 characters".into(),
            ));
        }
        if !is_loopback(&address) && api_token.is_none() {
            return Err(ConfigError(
                "WOR_API_TOKEN is required when WOR_ADDR is not loopback".into(),
            ));
        }
        let web_dir = web_dir.or_else(|| {
            let default = PathBuf::from("apps/web/build");
            default.is_dir().then_some(default)
        });
        Ok(Self {
            address,
            database_path,
            web_dir,
            api_token,
        })
    }
}

fn is_loopback(address: &str) -> bool {
    address.starts_with("127.")
        || address == "localhost"
        || address.starts_with("localhost:")
        || address.starts_with("[::1]")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(address: &str, token: Option<&str>) -> Result<ServerConfig, ConfigError> {
        ServerConfig::new(
            address.into(),
            PathBuf::from("test.sqlite3"),
            None,
            token.map(str::to_string),
        )
    }

    #[test]
    fn loopback_without_token_is_allowed() {
        assert!(config("127.0.0.1:8787", None).is_ok());
        assert!(config("localhost:8787", None).is_ok());
        assert!(config("[::1]:8787", None).is_ok());
    }

    #[test]
    fn non_loopback_requires_a_long_enough_token() {
        assert!(config("0.0.0.0:8787", None).is_err());
        assert!(config("0.0.0.0:8787", Some("short")).is_err());
        assert!(config("0.0.0.0:8787", Some("   ")).is_err());
        assert!(config("0.0.0.0:8787", Some("0123456789abcdef")).is_ok());
    }

    #[test]
    fn rejects_an_empty_address() {
        assert!(config("   ", None).is_err());
    }
}
