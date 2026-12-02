//! Shared application services for every WOR interface.
//!
//! `Workbench` owns persistence and application rules. Desktop, TUI, and the
//! HTTP API call these methods instead of talking to the database directly.
//!
//! Tool-enabled runs use `Workbench::run_agent_with_tools` together with
//! `ToolSpec`, `ProviderEvent::ToolCalls`, and `ToolRuntime`: the provider
//! adapter streams tool calls, the security policy decides access, and the
//! guarded executor runs the tool before results are fed back.
#![forbid(unsafe_code)]

mod error;
mod events;
mod provider;
mod store;
mod tools;
mod workbench;

pub use error::AppError;
pub use provider::{
    ChatMessage, ChatProvider, ChatRequest, DemoProvider, OpenAiProvider, ProviderError,
    ProviderEvent, ToolCall, ToolSpec, create_provider,
};
pub use tools::ToolRuntime;
pub use workbench::Workbench;
