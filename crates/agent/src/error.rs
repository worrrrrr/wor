//! Errors raised while configuring, calling, or running the agent.

use std::fmt;

/// Failure from the agent core.
///
/// Every variant is recoverable by the caller: nothing here panics, and
/// [`AgentError::MissingApiKey`] is reported as a value rather than an exit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AgentError {
    /// `WOR_API_KEY` was absent or blank.
    MissingApiKey,
    /// Configuration was rejected.
    Configuration(String),
    /// The request could not be sent.
    Request(String),
    /// The endpoint answered with something unusable.
    Response(String),
    /// A tool failed while running.
    Tool { name: String, message: String },
    /// The model asked for a tool that is not registered.
    UnknownTool(String),
    /// A built-in tool rejected its input or hit a filesystem error.
    Input(String),
}

impl fmt::Display for AgentError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingApiKey => {
                write!(f, "WOR_API_KEY is not set; set it to call the model API")
            }
            Self::Configuration(message) => write!(f, "configuration error: {message}"),
            Self::Request(message) => write!(f, "request failed: {message}"),
            Self::Response(message) => write!(f, "response rejected: {message}"),
            Self::Tool { name, message } => write!(f, "tool `{name}` failed: {message}"),
            Self::UnknownTool(name) => write!(f, "unknown tool `{name}`"),
            Self::Input(message) => write!(f, "input error: {message}"),
        }
    }
}

impl std::error::Error for AgentError {}

impl From<std::io::Error> for AgentError {
    fn from(error: std::io::Error) -> Self {
        Self::Input(error.to_string())
    }
}
