//! Application errors returned by the shared services.

use std::fmt;

/// Failure returned by an application service.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AppError {
    /// The requested record does not exist.
    NotFound { entity: &'static str, id: String },
    /// Input did not satisfy the application's validation rules.
    Validation(String),
    /// The persistence layer failed.
    Storage(String),
    /// A model provider failed or is misconfigured.
    Provider(String),
    /// The security policy denied a tool invocation.
    PermissionDenied { tool: String },
    /// A tool failed to execute or is unknown.
    Tool(String),
}

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::NotFound { entity, id } => write!(f, "{entity} {id} not found"),
            Self::Validation(message) => write!(f, "invalid input: {message}"),
            Self::Storage(message) => write!(f, "storage error: {message}"),
            Self::Provider(message) => write!(f, "provider error: {message}"),
            Self::PermissionDenied { tool } => {
                write!(f, "permission denied for tool `{tool}`")
            }
            Self::Tool(message) => write!(f, "tool error: {message}"),
        }
    }
}

impl std::error::Error for AppError {}

impl From<rusqlite::Error> for AppError {
    fn from(error: rusqlite::Error) -> Self {
        Self::Storage(error.to_string())
    }
}
