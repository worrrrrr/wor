//! Agent planning and tool orchestration.
//!
//! This crate is the small, self-contained core of a personal agent: an
//! OpenAI-compatible chat transport, a read-only tool set, and a bounded
//! tool-calling loop. It owns no UI and no persistence; callers pass in a
//! [`Transport`] and a [`ToolSet`].
//!
//! ```no_run
//! # async fn run() -> Result<(), wor_agent::AgentError> {
//! use std::path::PathBuf;
//! use wor_agent::{Agent, Config, OpenAiTransport, ToolSet};
//!
//! let config = Config::from_env()?;
//! let transport = OpenAiTransport::new(&config);
//! let tools = ToolSet::builtin(PathBuf::from("."));
//! let agent = Agent::new(&transport, &tools, &config.model, config.max_steps)?;
//! let outcome = agent.run("You are a careful assistant.", "hi").await?;
//! println!("{}", outcome.text);
//! # Ok(())
//! # }
//! ```
#![forbid(unsafe_code)]

use std::future::Future;

mod agent;
mod chat;
mod config;
mod error;
mod tool;

pub use agent::{Agent, RunOutcome};
pub use chat::{
    BoxFuture, ChatMessage, ChatRequest, ChatResponse, OpenAiTransport, Role, ToolCall, ToolSpec,
    Transport, parse_response,
};
pub use config::{Config, DEFAULT_BASE_URL, DEFAULT_MAX_STEPS, DEFAULT_MODEL};
pub use error::AgentError;
pub use tool::{
    ListDirTool, MAX_LIST_ENTRIES, MAX_READ_BYTES, NowTool, ReadFileTool, Tool, ToolSet,
    format_iso8601,
};

/// Run a future on a fresh current-thread Tokio runtime.
///
/// Lets the CLI and other synchronous callers drive [`Agent::run`] without
/// depending on Tokio themselves.
pub fn block_on<F: Future>(future: F) -> Result<F::Output, AgentError> {
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .map_err(|error| AgentError::Configuration(format!("could not start runtime: {error}")))?;
    Ok(runtime.block_on(future))
}
