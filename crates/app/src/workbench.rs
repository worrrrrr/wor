//! The shared workbench service used by every interface.

use std::path::Path;
use std::sync::mpsc::Receiver;
use std::time::{SystemTime, UNIX_EPOCH};

use rusqlite::{Connection, OptionalExtension, Row, params};
use uuid::Uuid;
use wor_models::{
    Agent, AgentId, AppEvent, AppSettings, Conversation, ConversationId, Message, MessageId,
    ProviderConfig, ProviderKind, Role,
};

use crate::AppError;
use crate::events::EventBus;
use crate::store::Database;

/// Owns the application's records and business rules.
///
/// Every interface should use one shared `Workbench` (wrapped in `Arc` when it
/// is shared across threads) instead of opening the database itself.
pub struct Workbench {
    database: Database,
    events: EventBus,
}

impl Workbench {
    /// Open a SQLite database file, creating and migrating it if needed.
    pub fn open(path: impl AsRef<Path>) -> Result<Self, AppError> {
        Ok(Self {
            database: Database::open(path)?,
            events: EventBus::default(),
        })
    }

    /// Open a throwaway in-memory database. Useful for tests and demos.
    pub fn in_memory() -> Result<Self, AppError> {
        Ok(Self {
            database: Database::in_memory()?,
            events: EventBus::default(),
        })
    }

    /// Subscribe to application events published after this call.
    pub fn subscribe(&self) -> Receiver<AppEvent> {
        self.events.subscribe()
    }

    /// Create an agent.
    pub fn create_agent(&self, name: &str, instructions: &str) -> Result<Agent, AppError> {
        let name = required_text("agent name", name, 120)?;
        let instructions = bounded_text("agent instructions", instructions, 20_000)?;
        let now = now_millis();
        let agent = Agent {
            id: AgentId::new(),
            name,
            instructions,
            created_at: now,
            updated_at: now,
        };
        self.database.with(|connection| {
            connection.execute(
                "INSERT INTO agents (id, name, instructions, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    agent.id.to_string(),
                    agent.name,
                    agent.instructions,
                    agent.created_at,
                    agent.updated_at
                ],
            )?;
            Ok(())
        })?;
        self.events.publish(AppEvent::AgentCreated {
            agent: agent.clone(),
        });
        Ok(agent)
    }

    /// List agents in creation order.
    pub fn list_agents(&self) -> Result<Vec<Agent>, AppError> {
        self.database.with(|connection| {
            let mut statement = connection.prepare(
                "SELECT id, name, instructions, created_at, updated_at
                 FROM agents ORDER BY created_at ASC, rowid ASC",
            )?;
            let agents = statement
                .query_map([], agent_from_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(agents)
        })
    }

    /// Fetch one agent.
    pub fn get_agent(&self, id: AgentId) -> Result<Agent, AppError> {
        self.database
            .with(|connection| get_agent_in(connection, id))
    }

    /// Replace an agent's name and instructions.
    pub fn update_agent(
        &self,
        id: AgentId,
        name: &str,
        instructions: &str,
    ) -> Result<Agent, AppError> {
        let name = required_text("agent name", name, 120)?;
        let instructions = bounded_text("agent instructions", instructions, 20_000)?;
        let now = now_millis();
        let agent = self.database.with(|connection| {
            let changed = connection.execute(
                "UPDATE agents SET name = ?1, instructions = ?2, updated_at = ?3
                 WHERE id = ?4",
                params![name, instructions, now, id.to_string()],
            )?;
            if changed == 0 {
                return Err(not_found("agent", id));
            }
            get_agent_in(connection, id)
        })?;
        self.events.publish(AppEvent::AgentUpdated {
            agent: agent.clone(),
        });
        Ok(agent)
    }

    /// Delete an agent together with its conversations and messages.
    pub fn delete_agent(&self, id: AgentId) -> Result<(), AppError> {
        let changed = self.database.with(|connection| {
            Ok(connection.execute("DELETE FROM agents WHERE id = ?1", params![id.to_string()])?)
        })?;
        if changed == 0 {
            return Err(not_found("agent", id));
        }
        self.events.publish(AppEvent::AgentDeleted { agent_id: id });
        Ok(())
    }

    /// Create a conversation for an existing agent.
    pub fn create_conversation(
        &self,
        agent_id: AgentId,
        title: &str,
    ) -> Result<Conversation, AppError> {
        let title = required_text("conversation title", title, 200)?;
        let now = now_millis();
        let conversation = Conversation {
            id: ConversationId::new(),
            agent_id,
            title,
            created_at: now,
            updated_at: now,
        };
        self.database.with(|connection| {
            if !agent_exists(connection, agent_id)? {
                return Err(not_found("agent", agent_id));
            }
            connection.execute(
                "INSERT INTO conversations (id, agent_id, title, created_at, updated_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    conversation.id.to_string(),
                    conversation.agent_id.to_string(),
                    conversation.title,
                    conversation.created_at,
                    conversation.updated_at
                ],
            )?;
            Ok(())
        })?;
        self.events.publish(AppEvent::ConversationCreated {
            conversation: conversation.clone(),
        });
        Ok(conversation)
    }

    /// List conversations, optionally limited to one agent.
    pub fn list_conversations(
        &self,
        agent_id: Option<AgentId>,
    ) -> Result<Vec<Conversation>, AppError> {
        self.database.with(|connection| match agent_id {
            Some(agent_id) => {
                let mut statement = connection.prepare(
                    "SELECT id, agent_id, title, created_at, updated_at
                     FROM conversations WHERE agent_id = ?1
                     ORDER BY updated_at DESC, rowid DESC",
                )?;
                let conversations = statement
                    .query_map(params![agent_id.to_string()], conversation_from_row)?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(conversations)
            }
            None => {
                let mut statement = connection.prepare(
                    "SELECT id, agent_id, title, created_at, updated_at
                     FROM conversations ORDER BY updated_at DESC, rowid DESC",
                )?;
                let conversations = statement
                    .query_map([], conversation_from_row)?
                    .collect::<rusqlite::Result<Vec<_>>>()?;
                Ok(conversations)
            }
        })
    }

    /// Fetch one conversation.
    pub fn get_conversation(&self, id: ConversationId) -> Result<Conversation, AppError> {
        self.database
            .with(|connection| get_conversation_in(connection, id))
    }

    /// Rename a conversation.
    pub fn rename_conversation(
        &self,
        id: ConversationId,
        title: &str,
    ) -> Result<Conversation, AppError> {
        let title = required_text("conversation title", title, 200)?;
        let now = now_millis();
        let conversation = self.database.with(|connection| {
            let changed = connection.execute(
                "UPDATE conversations SET title = ?1, updated_at = ?2 WHERE id = ?3",
                params![title, now, id.to_string()],
            )?;
            if changed == 0 {
                return Err(not_found("conversation", id));
            }
            get_conversation_in(connection, id)
        })?;
        self.events.publish(AppEvent::ConversationUpdated {
            conversation: conversation.clone(),
        });
        Ok(conversation)
    }

    /// Delete a conversation and its messages.
    pub fn delete_conversation(&self, id: ConversationId) -> Result<(), AppError> {
        let changed = self.database.with(|connection| {
            Ok(connection.execute(
                "DELETE FROM conversations WHERE id = ?1",
                params![id.to_string()],
            )?)
        })?;
        if changed == 0 {
            return Err(not_found("conversation", id));
        }
        self.events.publish(AppEvent::ConversationDeleted {
            conversation_id: id,
        });
        Ok(())
    }

    /// Append a message to an existing conversation.
    pub fn append_message(
        &self,
        conversation_id: ConversationId,
        role: Role,
        content: &str,
    ) -> Result<Message, AppError> {
        let content = required_text("message content", content, 100_000)?;
        let now = now_millis();
        let message = Message {
            id: MessageId::new(),
            conversation_id,
            role,
            content,
            created_at: now,
        };
        self.database.with(|connection| {
            let transaction = connection.transaction()?;
            let exists: Option<i64> = transaction
                .query_row(
                    "SELECT 1 FROM conversations WHERE id = ?1",
                    params![conversation_id.to_string()],
                    |row| row.get(0),
                )
                .optional()?;
            if exists.is_none() {
                return Err(not_found("conversation", conversation_id));
            }
            transaction.execute(
                "INSERT INTO messages (id, conversation_id, role, content, created_at)
                 VALUES (?1, ?2, ?3, ?4, ?5)",
                params![
                    message.id.to_string(),
                    message.conversation_id.to_string(),
                    message.role.as_str(),
                    message.content,
                    message.created_at
                ],
            )?;
            transaction.execute(
                "UPDATE conversations SET updated_at = ?1 WHERE id = ?2",
                params![now, conversation_id.to_string()],
            )?;
            transaction.commit()?;
            Ok(())
        })?;
        self.events.publish(AppEvent::MessageAppended {
            message: message.clone(),
        });
        Ok(message)
    }

    /// List messages in chronological order.
    pub fn list_messages(&self, conversation_id: ConversationId) -> Result<Vec<Message>, AppError> {
        self.database.with(|connection| {
            if !conversation_exists(connection, conversation_id)? {
                return Err(not_found("conversation", conversation_id));
            }
            let mut statement = connection.prepare(
                "SELECT id, conversation_id, role, content, created_at
                 FROM messages WHERE conversation_id = ?1
                 ORDER BY created_at ASC, rowid ASC",
            )?;
            let messages = statement
                .query_map(params![conversation_id.to_string()], message_from_row)?
                .collect::<rusqlite::Result<Vec<_>>>()?;
            Ok(messages)
        })
    }

    /// Execute the agent's instructions plus conversation history through a
    /// provider, streaming deltas as events and storing the assistant reply.
    pub fn run_agent(
        &self,
        agent_id: AgentId,
        conversation_id: ConversationId,
        provider: &dyn crate::ChatProvider,
    ) -> Result<Message, AppError> {
        self.run_agent_cancellable(
            agent_id,
            conversation_id,
            provider,
            &std::sync::atomic::AtomicBool::new(false),
        )
    }

    /// Like [`Self::run_agent`], but stops when `cancel` becomes true.
    pub fn run_agent_cancellable(
        &self,
        agent_id: AgentId,
        conversation_id: ConversationId,
        provider: &dyn crate::ChatProvider,
        cancel: &std::sync::atomic::AtomicBool,
    ) -> Result<Message, AppError> {
        use crate::{ChatMessage, ChatRequest, ProviderEvent};
        use std::sync::atomic::Ordering;

        let agent = self.get_agent(agent_id)?;
        let conversation = self.get_conversation(conversation_id)?;
        if conversation.agent_id != agent_id {
            return Err(AppError::Validation(
                "conversation does not belong to the selected agent".into(),
            ));
        }
        let mut messages = Vec::new();
        if !agent.instructions.trim().is_empty() {
            messages.push(ChatMessage {
                role: Role::System,
                content: agent.instructions.clone(),
                tool_call_id: None,
                tool_calls: Vec::new(),
            });
        }
        for message in self.list_messages(conversation_id)? {
            messages.push(ChatMessage {
                role: message.role,
                content: message.content,
                tool_call_id: None,
                tool_calls: Vec::new(),
            });
        }
        let request = ChatRequest {
            model: None,
            messages,
            tools: Vec::new(),
        };
        let mut complete = String::new();
        provider
            .stream(&request, &mut |event| {
                if cancel.load(Ordering::Relaxed) {
                    return false;
                }
                match event {
                    ProviderEvent::Delta(delta) => {
                        if !delta.is_empty() {
                            self.events.publish(AppEvent::AssistantDelta {
                                conversation_id,
                                delta: delta.clone(),
                            });
                            complete.push_str(&delta);
                        }
                        true
                    }
                    ProviderEvent::Completed(text) => {
                        complete = text;
                        true
                    }
                    // A non-tool run ignores model tool requests.
                    ProviderEvent::ToolCalls(_) => true,
                }
            })
            .map_err(|error| AppError::Provider(error.to_string()))?;
        if cancel.load(Ordering::Relaxed) {
            return Err(AppError::Provider("provider stream cancelled".into()));
        }
        if complete.trim().is_empty() {
            return Err(AppError::Provider("provider returned no text".into()));
        }
        self.append_message(conversation_id, Role::Assistant, &complete)
    }

    /// Run an agent that may call tools, enforcing the supplied policy before
    /// each execution and feeding results back to the provider.
    ///
    /// The loop is bounded to five model turns. Only the final assistant text is
    /// stored; tool exchanges stay inside this run.
    pub fn run_agent_with_tools(
        &self,
        agent_id: AgentId,
        conversation_id: ConversationId,
        provider: &dyn crate::ChatProvider,
        tools: &[crate::ToolSpec],
        runtime: &mut crate::ToolRuntime<'_>,
    ) -> Result<Message, AppError> {
        use crate::{ChatMessage, ChatRequest, ProviderEvent};
        use wor_security::Permission;

        let agent = self.get_agent(agent_id)?;
        let conversation = self.get_conversation(conversation_id)?;
        if conversation.agent_id != agent_id {
            return Err(AppError::Validation(
                "conversation does not belong to the selected agent".into(),
            ));
        }
        let mut messages = Vec::new();
        if !agent.instructions.trim().is_empty() {
            messages.push(ChatMessage {
                role: Role::System,
                content: agent.instructions.clone(),
                tool_call_id: None,
                tool_calls: Vec::new(),
            });
        }
        for message in self.list_messages(conversation_id)? {
            messages.push(ChatMessage {
                role: message.role,
                content: message.content,
                tool_call_id: None,
                tool_calls: Vec::new(),
            });
        }

        for _ in 0..5 {
            let mut text = String::new();
            let mut calls = Vec::new();
            provider
                .stream(
                    &ChatRequest {
                        model: None,
                        messages: messages.clone(),
                        tools: tools.to_vec(),
                    },
                    &mut |event| match event {
                        ProviderEvent::Delta(delta) => {
                            if !delta.is_empty() {
                                self.events.publish(AppEvent::AssistantDelta {
                                    conversation_id,
                                    delta: delta.clone(),
                                });
                                text.push_str(&delta);
                            }
                            true
                        }
                        ProviderEvent::ToolCalls(requested) => {
                            calls = requested;
                            true
                        }
                        ProviderEvent::Completed(complete) => {
                            text = complete;
                            true
                        }
                    },
                )
                .map_err(|error| AppError::Provider(error.to_string()))?;

            if calls.is_empty() {
                if text.trim().is_empty() {
                    return Err(AppError::Provider("provider returned no text".into()));
                }
                return self.append_message(conversation_id, Role::Assistant, &text);
            }

            messages.push(ChatMessage {
                role: Role::Assistant,
                content: text,
                tool_call_id: None,
                tool_calls: calls.clone(),
            });
            for call in calls {
                let Some(tool) = runtime.registry.get(&call.name) else {
                    return Err(AppError::Tool(format!("unknown tool `{}`", call.name)));
                };
                if runtime.policy.decide(&call.name) != Permission::Allow {
                    return Err(AppError::PermissionDenied { tool: call.name });
                }
                let output = (runtime.executor)(tool, &call.arguments).map_err(AppError::Tool)?;
                messages.push(ChatMessage {
                    role: Role::Tool,
                    content: output,
                    tool_call_id: Some(call.id),
                    tool_calls: Vec::new(),
                });
            }
        }
        Err(AppError::Provider(
            "tool loop exceeded five model turns".into(),
        ))
    }

    /// Current settings, with defaults for anything never saved.
    pub fn settings(&self) -> Result<AppSettings, AppError> {
        self.database.with(|connection| {
            let kind = match read_setting(connection, "provider_kind")? {
                Some(value) => ProviderKind::from_storage(&value).ok_or_else(|| {
                    AppError::Storage(format!("unknown provider kind in storage: {value}"))
                })?,
                None => ProviderKind::Demo,
            };
            Ok(AppSettings {
                provider: ProviderConfig {
                    kind,
                    base_url: read_setting(connection, "provider_base_url")?,
                    model: read_setting(connection, "provider_model")?,
                },
            })
        })
    }

    /// Replace the stored settings.
    pub fn update_settings(&self, settings: &AppSettings) -> Result<AppSettings, AppError> {
        let base_url = validate_base_url(settings.provider.base_url.as_deref())?;
        let model = validate_model(settings.provider.model.as_deref())?;
        let stored = AppSettings {
            provider: ProviderConfig {
                kind: settings.provider.kind,
                base_url,
                model,
            },
        };
        self.database.with(|connection| {
            let transaction = connection.transaction()?;
            transaction.execute("DELETE FROM settings", [])?;
            write_setting(&transaction, "provider_kind", stored.provider.kind.as_str())?;
            if let Some(base_url) = &stored.provider.base_url {
                write_setting(&transaction, "provider_base_url", base_url)?;
            }
            if let Some(model) = &stored.provider.model {
                write_setting(&transaction, "provider_model", model)?;
            }
            transaction.commit()?;
            Ok(())
        })?;
        self.events.publish(AppEvent::SettingsUpdated {
            settings: stored.clone(),
        });
        Ok(stored)
    }
}

fn now_millis() -> i64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|duration| duration.as_millis() as i64)
        .unwrap_or(0)
}

fn required_text(label: &str, value: &str, max_chars: usize) -> Result<String, AppError> {
    let value = bounded_text(label, value, max_chars)?;
    if value.trim().is_empty() {
        return Err(AppError::Validation(format!("{label} is required")));
    }
    Ok(value)
}

fn bounded_text(label: &str, value: &str, max_chars: usize) -> Result<String, AppError> {
    if value.chars().count() > max_chars {
        return Err(AppError::Validation(format!(
            "{label} must be at most {max_chars} characters"
        )));
    }
    Ok(value.trim().to_string())
}

fn validate_base_url(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if !(value.starts_with("http://") || value.starts_with("https://")) {
        return Err(AppError::Validation(
            "provider base URL must start with http:// or https://".into(),
        ));
    }
    Ok(Some(value.to_string()))
}

fn validate_model(value: Option<&str>) -> Result<Option<String>, AppError> {
    let Some(value) = value else {
        return Ok(None);
    };
    let value = value.trim();
    if value.is_empty() {
        return Ok(None);
    }
    if value.chars().count() > 200 {
        return Err(AppError::Validation(
            "provider model must be at most 200 characters".into(),
        ));
    }
    Ok(Some(value.to_string()))
}

fn not_found(entity: &'static str, id: impl std::fmt::Display) -> AppError {
    AppError::NotFound {
        entity,
        id: id.to_string(),
    }
}

fn agent_exists(connection: &Connection, id: AgentId) -> Result<bool, AppError> {
    let exists: Option<i64> = connection
        .query_row(
            "SELECT 1 FROM agents WHERE id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(exists.is_some())
}

fn conversation_exists(connection: &Connection, id: ConversationId) -> Result<bool, AppError> {
    let exists: Option<i64> = connection
        .query_row(
            "SELECT 1 FROM conversations WHERE id = ?1",
            params![id.to_string()],
            |row| row.get(0),
        )
        .optional()?;
    Ok(exists.is_some())
}

fn get_agent_in(connection: &Connection, id: AgentId) -> Result<Agent, AppError> {
    connection
        .query_row(
            "SELECT id, name, instructions, created_at, updated_at
             FROM agents WHERE id = ?1",
            params![id.to_string()],
            agent_from_row,
        )
        .optional()?
        .ok_or_else(|| not_found("agent", id))
}

fn get_conversation_in(
    connection: &Connection,
    id: ConversationId,
) -> Result<Conversation, AppError> {
    connection
        .query_row(
            "SELECT id, agent_id, title, created_at, updated_at
             FROM conversations WHERE id = ?1",
            params![id.to_string()],
            conversation_from_row,
        )
        .optional()?
        .ok_or_else(|| not_found("conversation", id))
}

fn data_error(message: String) -> rusqlite::Error {
    rusqlite::Error::FromSqlConversionFailure(
        0,
        rusqlite::types::Type::Text,
        Box::new(std::io::Error::new(
            std::io::ErrorKind::InvalidData,
            message,
        )),
    )
}

fn parse_uuid(value: &str, label: &'static str) -> rusqlite::Result<Uuid> {
    Uuid::parse_str(value)
        .map_err(|error| data_error(format!("invalid {label} id in storage: {error}")))
}

fn agent_from_row(row: &Row<'_>) -> rusqlite::Result<Agent> {
    let id: String = row.get(0)?;
    Ok(Agent {
        id: AgentId::from_uuid(parse_uuid(&id, "agent")?),
        name: row.get(1)?,
        instructions: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

fn conversation_from_row(row: &Row<'_>) -> rusqlite::Result<Conversation> {
    let id: String = row.get(0)?;
    let agent_id: String = row.get(1)?;
    Ok(Conversation {
        id: ConversationId::from_uuid(parse_uuid(&id, "conversation")?),
        agent_id: AgentId::from_uuid(parse_uuid(&agent_id, "agent")?),
        title: row.get(2)?,
        created_at: row.get(3)?,
        updated_at: row.get(4)?,
    })
}

fn message_from_row(row: &Row<'_>) -> rusqlite::Result<Message> {
    let id: String = row.get(0)?;
    let conversation_id: String = row.get(1)?;
    let role: String = row.get(2)?;
    Ok(Message {
        id: MessageId::from_uuid(parse_uuid(&id, "message")?),
        conversation_id: ConversationId::from_uuid(parse_uuid(&conversation_id, "conversation")?),
        role: Role::from_storage(&role)
            .ok_or_else(|| data_error(format!("unknown message role in storage: {role}")))?,
        content: row.get(3)?,
        created_at: row.get(4)?,
    })
}

fn read_setting(connection: &Connection, key: &str) -> Result<Option<String>, AppError> {
    Ok(connection
        .query_row(
            "SELECT value FROM settings WHERE key = ?1",
            params![key],
            |row| row.get(0),
        )
        .optional()?)
}

fn write_setting(connection: &Connection, key: &str, value: &str) -> Result<(), AppError> {
    connection.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2)",
        params![key, value],
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn workbench() -> Workbench {
        Workbench::in_memory().unwrap()
    }

    fn seeded_agent(workbench: &Workbench) -> Agent {
        workbench.create_agent("Assistant", "Be concise.").unwrap()
    }

    #[test]
    fn creates_lists_and_updates_agents() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        assert_eq!(workbench.list_agents().unwrap(), vec![agent.clone()]);
        assert_eq!(workbench.get_agent(agent.id).unwrap(), agent);

        let updated = workbench
            .update_agent(agent.id, "Editor", "Be precise.")
            .unwrap();
        assert_eq!(updated.name, "Editor");
        assert_eq!(updated.instructions, "Be precise.");
        assert_eq!(updated.created_at, agent.created_at);
        assert!(updated.updated_at >= agent.updated_at);
        assert_eq!(workbench.get_agent(agent.id).unwrap(), updated);
    }

    #[test]
    fn rejects_invalid_agent_input() {
        let workbench = workbench();
        assert!(matches!(
            workbench.create_agent("   ", ""),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            workbench.create_agent(&"x".repeat(121), ""),
            Err(AppError::Validation(_))
        ));
        assert!(workbench.list_agents().unwrap().is_empty());
    }

    #[test]
    fn conversation_requires_an_existing_agent() {
        let workbench = workbench();
        let error = workbench
            .create_conversation(AgentId::new(), "Missing")
            .unwrap_err();
        assert!(matches!(
            error,
            AppError::NotFound {
                entity: "agent",
                ..
            }
        ));
    }

    #[test]
    fn manages_conversations() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let first = workbench
            .create_conversation(agent.id, "First topic")
            .unwrap();
        let second = workbench
            .create_conversation(agent.id, "Second topic")
            .unwrap();

        assert_eq!(workbench.get_conversation(first.id).unwrap(), first);
        let listed = workbench.list_conversations(Some(agent.id)).unwrap();
        assert_eq!(listed.len(), 2);
        assert!(listed.iter().any(|item| item.id == second.id));

        let renamed = workbench
            .rename_conversation(first.id, "Renamed topic")
            .unwrap();
        assert_eq!(renamed.title, "Renamed topic");

        workbench.delete_conversation(first.id).unwrap();
        assert_eq!(
            workbench.get_conversation(first.id).unwrap_err(),
            AppError::NotFound {
                entity: "conversation",
                id: first.id.to_string(),
            }
        );
    }

    #[test]
    fn appends_and_lists_messages_in_order() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();

        let first = workbench
            .append_message(conversation.id, Role::User, "Hello")
            .unwrap();
        let second = workbench
            .append_message(conversation.id, Role::Assistant, "Hi")
            .unwrap();

        let messages = workbench.list_messages(conversation.id).unwrap();
        assert_eq!(messages, vec![first, second]);
        let current = workbench.get_conversation(conversation.id).unwrap();
        assert!(current.updated_at >= conversation.updated_at);
    }

    #[test]
    fn rejects_empty_or_unknown_message_targets() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        assert!(matches!(
            workbench.append_message(conversation.id, Role::User, "  "),
            Err(AppError::Validation(_))
        ));
        assert!(matches!(
            workbench.append_message(ConversationId::new(), Role::User, "Hello"),
            Err(AppError::NotFound { .. })
        ));
    }

    #[test]
    fn deleting_an_agent_cascades_to_conversations_and_messages() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, Role::User, "Hello")
            .unwrap();

        workbench.delete_agent(agent.id).unwrap();

        assert!(workbench.list_agents().unwrap().is_empty());
        assert!(workbench.list_conversations(None).unwrap().is_empty());
        assert!(matches!(
            workbench.list_messages(conversation.id),
            Err(AppError::NotFound { .. })
        ));
    }

    #[test]
    fn settings_default_to_demo_and_validate_urls() {
        let workbench = workbench();
        let defaults = workbench.settings().unwrap();
        assert_eq!(defaults.provider.kind, ProviderKind::Demo);
        assert_eq!(defaults.provider.base_url, None);

        let mut settings = defaults.clone();
        settings.provider.base_url = Some("ftp://example.com".into());
        assert!(matches!(
            workbench.update_settings(&settings),
            Err(AppError::Validation(_))
        ));

        let mut settings = defaults;
        settings.provider.kind = ProviderKind::OpenAiCompatible;
        settings.provider.base_url = Some("https://api.example.com/v1".into());
        settings.provider.model = Some("example-model".into());
        let stored = workbench.update_settings(&settings).unwrap();
        assert_eq!(stored, settings);
        assert_eq!(workbench.settings().unwrap(), settings);
    }

    #[test]
    fn publishes_events_to_subscribers() {
        let workbench = workbench();
        let events = workbench.subscribe();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, Role::User, "Hello")
            .unwrap();

        assert!(matches!(
            events.try_recv().unwrap(),
            AppEvent::AgentCreated { agent: created } if created.id == agent.id
        ));
        assert!(matches!(
            events.try_recv().unwrap(),
            AppEvent::ConversationCreated { conversation: created }
                if created.id == conversation.id
        ));
        assert!(matches!(
            events.try_recv().unwrap(),
            AppEvent::MessageAppended { message } if message.conversation_id == conversation.id
        ));
    }

    #[test]
    fn data_survives_reopening_the_database() {
        let path = std::env::temp_dir().join(format!("wor-app-{}.sqlite", Uuid::new_v4()));
        let (agent_id, conversation_id) = {
            let workbench = Workbench::open(&path).unwrap();
            let agent = workbench.create_agent("Writer", "Draft clearly.").unwrap();
            let conversation = workbench.create_conversation(agent.id, "Draft").unwrap();
            workbench
                .append_message(conversation.id, Role::User, "Start")
                .unwrap();
            (agent.id, conversation.id)
        };
        {
            let workbench = Workbench::open(&path).unwrap();
            assert_eq!(workbench.get_agent(agent_id).unwrap().name, "Writer");
            assert_eq!(
                workbench.get_conversation(conversation_id).unwrap().title,
                "Draft"
            );
            assert_eq!(workbench.list_messages(conversation_id).unwrap().len(), 1);
        }
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn runs_the_demo_provider_and_streams_events() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, Role::User, "hello")
            .unwrap();
        let events = workbench.subscribe();

        let reply = workbench
            .run_agent(agent.id, conversation.id, &crate::DemoProvider)
            .unwrap();

        assert_eq!(reply.role, Role::Assistant);
        assert!(reply.content.starts_with("[demo]"));
        assert!(matches!(
            events.try_recv().unwrap(),
            AppEvent::AssistantDelta { conversation_id, .. } if conversation_id == conversation.id
        ));
        assert!(matches!(
            events.try_recv().unwrap(),
            AppEvent::MessageAppended { message } if message.id == reply.id
        ));
        let messages = workbench.list_messages(conversation.id).unwrap();
        assert_eq!(messages.last().unwrap().id, reply.id);
    }

    #[test]
    fn rejects_running_an_agent_on_a_foreign_conversation() {
        let workbench = workbench();
        let first = seeded_agent(&workbench);
        let second = workbench.create_agent("Other", "").unwrap();
        let conversation = workbench.create_conversation(first.id, "Chat").unwrap();

        let error = workbench
            .run_agent(second.id, conversation.id, &crate::DemoProvider)
            .unwrap_err();
        assert!(matches!(error, AppError::Validation(_)));
    }

    #[test]
    fn map_provider_failures_to_application_errors() {
        struct FailingProvider;

        impl crate::ChatProvider for FailingProvider {
            fn name(&self) -> &'static str {
                "failing"
            }

            fn stream(
                &self,
                _: &crate::ChatRequest,
                _: &mut dyn FnMut(crate::ProviderEvent) -> bool,
            ) -> Result<(), crate::ProviderError> {
                Err(crate::ProviderError::Response("boom".into()))
            }
        }

        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();

        let error = workbench
            .run_agent(agent.id, conversation.id, &FailingProvider)
            .unwrap_err();
        assert!(matches!(error, AppError::Provider(message) if message.contains("boom")));
    }

    #[test]
    fn two_workbenches_share_one_database_file() {
        let path = std::env::temp_dir().join(format!("wor-shared-{}.sqlite3", Uuid::new_v4()));
        let first = Workbench::open(&path).unwrap();
        let agent = first.create_agent("Shared", "").unwrap();
        let conversation = first.create_conversation(agent.id, "Shared chat").unwrap();
        first
            .append_message(conversation.id, Role::User, "from A")
            .unwrap();
        drop(first);

        let second = Workbench::open(&path).unwrap();
        assert_eq!(second.get_agent(agent.id).unwrap().name, "Shared");
        second
            .append_message(conversation.id, Role::Assistant, "from B")
            .unwrap();
        assert_eq!(second.list_messages(conversation.id).unwrap().len(), 2);
        drop(second);

        let third = Workbench::open(&path).unwrap();
        assert_eq!(third.list_messages(conversation.id).unwrap().len(), 2);
        drop(third);
        for suffix in ["", "-wal", "-shm"] {
            let _ = std::fs::remove_file(format!("{}{suffix}", path.display()));
        }
    }

    #[test]
    fn cancellation_stops_the_run_without_storing_a_reply() {
        let workbench = workbench();
        let agent = seeded_agent(&workbench);
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, Role::User, "hello")
            .unwrap();
        let cancel = std::sync::atomic::AtomicBool::new(true);

        let error = workbench
            .run_agent_cancellable(agent.id, conversation.id, &crate::DemoProvider, &cancel)
            .unwrap_err();

        assert!(matches!(error, AppError::Provider(message) if message.contains("cancel")));
        assert_eq!(workbench.list_messages(conversation.id).unwrap().len(), 1);
    }
}
