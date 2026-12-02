//! Shared domain models and application contracts.
//!
//! These types are used by every WOR interface (Desktop, TUI, Web) and by the
//! shared application services in `wor-app`. They contain data and small
//! conversions only; persistence and business rules live in `wor-app`.
#![forbid(unsafe_code)]

use serde::{Deserialize, Serialize};
use std::fmt;
use uuid::Uuid;

macro_rules! id_type {
    ($name:ident, $label:literal) => {
        #[doc = concat!("Typed identifier for ", $label, ".")]
        #[derive(
            Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize,
        )]
        #[serde(transparent)]
        pub struct $name(pub Uuid);

        impl $name {
            /// Generate a new random identifier.
            pub fn new() -> Self {
                Self(Uuid::new_v4())
            }

            /// Wrap an existing UUID.
            pub fn from_uuid(value: Uuid) -> Self {
                Self(value)
            }

            /// Borrow the underlying UUID.
            pub fn as_uuid(&self) -> &Uuid {
                &self.0
            }
        }

        impl Default for $name {
            fn default() -> Self {
                Self::new()
            }
        }

        impl fmt::Display for $name {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                write!(f, "{}", self.0)
            }
        }

        impl std::str::FromStr for $name {
            type Err = uuid::Error;

            fn from_str(value: &str) -> Result<Self, Self::Err> {
                Ok(Self(Uuid::parse_str(value)?))
            }
        }
    };
}

id_type!(AgentId, "an agent");
id_type!(ConversationId, "a conversation");
id_type!(MessageId, "a message");

/// A configured agent: a name plus the instructions sent to the model.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Agent {
    pub id: AgentId,
    pub name: String,
    pub instructions: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// A conversation belonging to exactly one agent.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Conversation {
    pub id: ConversationId,
    pub agent_id: AgentId,
    pub title: String,
    pub created_at: i64,
    pub updated_at: i64,
}

/// Who produced a message.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Role {
    User,
    Assistant,
    System,
    /// Result of a tool call, sent back to the provider.
    Tool,
}

impl Role {
    /// Name used in storage and transport.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Assistant => "assistant",
            Self::System => "system",
            Self::Tool => "tool",
        }
    }

    /// Parse a stored or transported role.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "user" => Some(Self::User),
            "assistant" => Some(Self::Assistant),
            "system" => Some(Self::System),
            "tool" => Some(Self::Tool),
            _ => None,
        }
    }
}

/// One message in a conversation.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub conversation_id: ConversationId,
    pub role: Role,
    pub content: String,
    pub created_at: i64,
}

/// Supported model providers.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderKind {
    /// Deterministic local output, always labelled as demo data.
    #[default]
    Demo,
    /// Any server that implements the OpenAI chat-completions protocol.
    OpenAiCompatible,
}

impl ProviderKind {
    /// Name used in storage and transport.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Demo => "demo",
            Self::OpenAiCompatible => "open_ai_compatible",
        }
    }

    /// Parse a stored provider name.
    pub fn from_storage(value: &str) -> Option<Self> {
        match value {
            "demo" => Some(Self::Demo),
            "open_ai_compatible" => Some(Self::OpenAiCompatible),
            _ => None,
        }
    }
}

/// Provider configuration. API keys are never stored here; they come from the
/// process environment when a request is made.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderConfig {
    pub kind: ProviderKind,
    pub base_url: Option<String>,
    pub model: Option<String>,
}

impl Default for ProviderConfig {
    fn default() -> Self {
        Self {
            kind: ProviderKind::Demo,
            base_url: None,
            model: None,
        }
    }
}

/// Application-wide settings.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct AppSettings {
    pub provider: ProviderConfig,
}

/// Events emitted by the application services.
///
/// Interfaces subscribe to these to refresh lists and streams without polling
/// the database. Transport adapters (HTTP/SSE) forward them to remote clients.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AppEvent {
    AgentCreated {
        agent: Agent,
    },
    AgentUpdated {
        agent: Agent,
    },
    AgentDeleted {
        agent_id: AgentId,
    },
    ConversationCreated {
        conversation: Conversation,
    },
    ConversationUpdated {
        conversation: Conversation,
    },
    ConversationDeleted {
        conversation_id: ConversationId,
    },
    MessageAppended {
        message: Message,
    },
    AssistantDelta {
        conversation_id: ConversationId,
        delta: String,
    },
    SettingsUpdated {
        settings: AppSettings,
    },
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identifiers_round_trip_through_text() {
        let id = AgentId::new();
        let text = id.to_string();
        assert_eq!(text.parse::<AgentId>().unwrap(), id);
    }

    #[test]
    fn provider_names_are_stable() {
        assert_eq!(ProviderKind::Demo.as_str(), "demo");
        assert_eq!(
            ProviderKind::from_storage("open_ai_compatible"),
            Some(ProviderKind::OpenAiCompatible)
        );
        assert_eq!(ProviderKind::from_storage("unknown"), None);
    }

    #[test]
    fn roles_round_trip_through_storage_names() {
        for role in [Role::User, Role::Assistant, Role::System, Role::Tool] {
            assert_eq!(Role::from_storage(role.as_str()), Some(role));
        }
    }
}
