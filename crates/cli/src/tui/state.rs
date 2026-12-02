//! Testable state machine for the interactive terminal workbench.

use std::sync::Arc;

use wor_app::{AppError, Workbench};
use wor_models::{
    Agent, AgentId, AppSettings, Conversation, ConversationId, Message, ProviderKind,
};

/// Which pane receives navigation keys.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    Agents,
    Conversations,
    Input,
}

/// Current inline input, if any.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputMode {
    None,
    NewAgent,
    NewConversation,
    Message,
}

/// Request to run the selected agent after a message was appended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunRequest {
    pub agent_id: AgentId,
    pub conversation_id: ConversationId,
}

/// Everything the renderer needs.
pub struct AppState {
    pub workbench: Arc<Workbench>,
    pub agents: Vec<Agent>,
    pub conversations: Vec<Conversation>,
    pub messages: Vec<Message>,
    pub agent_index: usize,
    pub conversation_index: usize,
    pub focus: Focus,
    pub input_mode: InputMode,
    pub input: String,
    pub status: String,
    pub running: bool,
    pub streaming: String,
    pub settings: AppSettings,
}

impl AppState {
    /// Load agents and settings from the shared service.
    pub fn new(workbench: Arc<Workbench>) -> Result<Self, AppError> {
        let agents = workbench.list_agents()?;
        let settings = workbench.settings()?;
        let mut state = Self {
            workbench,
            agents,
            conversations: Vec::new(),
            messages: Vec::new(),
            agent_index: 0,
            conversation_index: 0,
            focus: Focus::Agents,
            input_mode: InputMode::None,
            input: String::new(),
            status: "a: new agent  c: new conversation  i: message  p: provider  q: quit".into(),
            running: false,
            streaming: String::new(),
            settings,
        };
        state.select_agent(0);
        Ok(state)
    }

    /// The provider shown in the header.
    pub fn provider_label(&self) -> String {
        match self.settings.provider.kind {
            ProviderKind::Demo => "demo".into(),
            ProviderKind::OpenAiCompatible => {
                let model = self
                    .settings
                    .provider
                    .model
                    .as_deref()
                    .unwrap_or("(no model)");
                format!("open-ai-compatible · {model}")
            }
        }
    }

    /// Currently selected agent.
    pub fn selected_agent(&self) -> Option<&Agent> {
        self.agents.get(self.agent_index)
    }

    /// Currently selected conversation.
    pub fn selected_conversation(&self) -> Option<&Conversation> {
        self.conversations.get(self.conversation_index)
    }

    /// Select an agent and load its conversations and messages.
    pub fn select_agent(&mut self, index: usize) {
        if self.agents.is_empty() {
            self.agent_index = 0;
            self.conversations.clear();
            self.messages.clear();
            return;
        }
        self.agent_index = index.min(self.agents.len() - 1);
        let agent_id = self.agents[self.agent_index].id;
        match self.workbench.list_conversations(Some(agent_id)) {
            Ok(conversations) => self.conversations = conversations,
            Err(error) => {
                self.conversations.clear();
                self.status = error.to_string();
            }
        }
        self.select_conversation(0);
    }

    /// Select a conversation and load its messages.
    pub fn select_conversation(&mut self, index: usize) {
        if self.conversations.is_empty() {
            self.conversation_index = 0;
            self.messages.clear();
            return;
        }
        self.conversation_index = index.min(self.conversations.len() - 1);
        let id = self.conversations[self.conversation_index].id;
        match self.workbench.list_messages(id) {
            Ok(messages) => self.messages = messages,
            Err(error) => {
                self.messages.clear();
                self.status = error.to_string();
            }
        }
    }

    /// Reload agents, keeping the current selection when possible.
    pub fn refresh_agents(&mut self) {
        let selected = self.selected_agent().map(|agent| agent.id);
        match self.workbench.list_agents() {
            Ok(agents) => {
                self.agents = agents;
                let index = selected
                    .and_then(|id| self.agents.iter().position(|agent| agent.id == id))
                    .unwrap_or(0);
                self.select_agent(index);
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Reload conversations for the selected agent.
    pub fn refresh_conversations(&mut self) {
        let selected = self.selected_conversation().map(|item| item.id);
        let Some(agent) = self.selected_agent().cloned() else {
            self.conversations.clear();
            self.messages.clear();
            return;
        };
        match self.workbench.list_conversations(Some(agent.id)) {
            Ok(conversations) => {
                self.conversations = conversations;
                let index = selected
                    .and_then(|id| self.conversations.iter().position(|item| item.id == id))
                    .unwrap_or(0);
                self.select_conversation(index);
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Reload messages for the selected conversation.
    pub fn refresh_messages(&mut self) {
        let Some(conversation) = self.selected_conversation() else {
            self.messages.clear();
            return;
        };
        match self.workbench.list_messages(conversation.id) {
            Ok(messages) => self.messages = messages,
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Move to the previous item in the focused list.
    pub fn move_up(&mut self) {
        match self.focus {
            Focus::Agents if self.agent_index > 0 => self.select_agent(self.agent_index - 1),
            Focus::Conversations if self.conversation_index > 0 => {
                self.select_conversation(self.conversation_index - 1)
            }
            _ => {}
        }
    }

    /// Move to the next item in the focused list.
    pub fn move_down(&mut self) {
        match self.focus {
            Focus::Agents if self.agent_index + 1 < self.agents.len() => {
                self.select_agent(self.agent_index + 1)
            }
            Focus::Conversations if self.conversation_index + 1 < self.conversations.len() => {
                self.select_conversation(self.conversation_index + 1)
            }
            _ => {}
        }
    }

    /// Cycle focus between the panes.
    pub fn cycle_focus(&mut self) {
        self.focus = match self.focus {
            Focus::Agents => Focus::Conversations,
            Focus::Conversations => Focus::Agents,
            Focus::Input => Focus::Agents,
        };
    }

    /// Enter inline input mode.
    pub fn begin_input(&mut self, mode: InputMode) {
        self.input_mode = mode;
        self.input.clear();
        self.focus = Focus::Input;
        self.status = match mode {
            InputMode::NewAgent => "New agent name (Enter to create, Esc to cancel)".into(),
            InputMode::NewConversation => {
                "New conversation title (Enter to create, Esc to cancel)".into()
            }
            InputMode::Message => "Message (Enter to send, Esc to cancel)".into(),
            InputMode::None => String::new(),
        };
    }

    /// Leave input mode without submitting.
    pub fn cancel_input(&mut self) {
        self.input_mode = InputMode::None;
        self.input.clear();
        self.focus = Focus::Agents;
        self.status = "Cancelled".into();
    }

    /// Append one typed character.
    pub fn push_char(&mut self, character: char) {
        if self.input_mode != InputMode::None {
            self.input.push(character);
        }
    }

    /// Remove the last typed character.
    pub fn pop_char(&mut self) {
        if self.input_mode != InputMode::None {
            self.input.pop();
        }
    }

    /// Submit the current input. Returns a run request when a message was sent.
    pub fn submit_input(&mut self) -> Option<RunRequest> {
        match self.input_mode {
            InputMode::None => None,
            InputMode::NewAgent => {
                let name = self.input.trim().to_string();
                if name.is_empty() {
                    self.status = "Agent name cannot be empty".into();
                    return None;
                }
                match self.workbench.create_agent(&name, "") {
                    Ok(agent) => {
                        self.finish_input();
                        self.refresh_agents();
                        self.status = format!("Created agent {}", agent.name);
                        let index = self
                            .agents
                            .iter()
                            .position(|item| item.id == agent.id)
                            .unwrap_or(0);
                        self.select_agent(index);
                    }
                    Err(error) => self.status = error.to_string(),
                }
                None
            }
            InputMode::NewConversation => {
                let Some(agent) = self.selected_agent().cloned() else {
                    self.status = "Create or select an agent first".into();
                    return None;
                };
                let title = self.input.trim().to_string();
                if title.is_empty() {
                    self.status = "Conversation title cannot be empty".into();
                    return None;
                }
                match self.workbench.create_conversation(agent.id, &title) {
                    Ok(conversation) => {
                        self.finish_input();
                        self.refresh_conversations();
                        self.status = format!("Created conversation {}", conversation.title);
                        let index = self
                            .conversations
                            .iter()
                            .position(|item| item.id == conversation.id)
                            .unwrap_or(0);
                        self.select_conversation(index);
                    }
                    Err(error) => self.status = error.to_string(),
                }
                None
            }
            InputMode::Message => {
                let Some(conversation) = self.selected_conversation() else {
                    self.status = "Create or select a conversation first".into();
                    return None;
                };
                let Some(agent_id) = self.selected_agent().map(|agent| agent.id) else {
                    self.status = "Select an agent first".into();
                    return None;
                };
                let content = self.input.trim().to_string();
                if content.is_empty() {
                    self.status = "Message cannot be empty".into();
                    return None;
                }
                match self.workbench.append_message(
                    conversation.id,
                    wor_models::Role::User,
                    &content,
                ) {
                    Ok(_) => {
                        let conversation_id = conversation.id;
                        self.finish_input();
                        self.refresh_messages();
                        self.streaming.clear();
                        self.running = true;
                        self.status = "Waiting for the model… (Esc cancels)".into();
                        Some(RunRequest {
                            agent_id,
                            conversation_id,
                        })
                    }
                    Err(error) => {
                        self.status = error.to_string();
                        None
                    }
                }
            }
        }
    }

    /// Switch between the Demo and OpenAI-compatible providers.
    ///
    /// Local Ollama defaults are used when no base URL or model is configured.
    pub fn toggle_provider(&mut self) {
        let mut settings = self.settings.clone();
        settings.provider.kind = match settings.provider.kind {
            ProviderKind::Demo => ProviderKind::OpenAiCompatible,
            ProviderKind::OpenAiCompatible => ProviderKind::Demo,
        };
        if settings.provider.kind == ProviderKind::OpenAiCompatible {
            if settings.provider.base_url.is_none() {
                settings.provider.base_url = std::env::var("WOR_BASE_URL")
                    .ok()
                    .or_else(|| Some("http://127.0.0.1:11434/v1".into()));
            }
            if settings.provider.model.is_none() {
                settings.provider.model = std::env::var("WOR_MODEL")
                    .ok()
                    .or_else(|| Some("lfm3:1.7b".into()));
            }
        }
        match self.workbench.update_settings(&settings) {
            Ok(stored) => {
                self.settings = stored;
                self.status = format!("Provider: {}", self.provider_label());
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Append a streamed delta for the selected conversation.
    pub fn apply_delta(&mut self, conversation_id: ConversationId, delta: &str) {
        if self.selected_conversation().map(|item| item.id) == Some(conversation_id) {
            self.streaming.push_str(delta);
        }
    }

    /// Apply the result of a background run.
    pub fn finish_run(&mut self, error: Option<String>) {
        self.running = false;
        self.streaming.clear();
        match error {
            Some(message) => self.status = message,
            None => {
                self.refresh_messages();
                self.status = "Reply received".into();
            }
        }
    }

    fn finish_input(&mut self) {
        self.input_mode = InputMode::None;
        self.input.clear();
        self.focus = Focus::Agents;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_data() -> AppState {
        let workbench = Arc::new(Workbench::in_memory().unwrap());
        let first = workbench.create_agent("First", "").unwrap();
        let second = workbench.create_agent("Second", "").unwrap();
        let first_chat = workbench
            .create_conversation(first.id, "First chat")
            .unwrap();
        workbench
            .append_message(first_chat.id, wor_models::Role::User, "hello")
            .unwrap();
        workbench
            .create_conversation(second.id, "Second chat")
            .unwrap();
        AppState::new(workbench).unwrap()
    }

    #[test]
    fn selecting_agents_loads_their_conversations_and_messages() {
        let mut state = state_with_data();
        assert_eq!(state.selected_agent().unwrap().name, "First");
        assert_eq!(state.conversations[0].title, "First chat");
        assert_eq!(state.messages.len(), 1);

        state.select_agent(1);
        assert_eq!(state.selected_agent().unwrap().name, "Second");
        assert_eq!(state.conversations[0].title, "Second chat");
        assert!(state.messages.is_empty());

        state.select_agent(99);
        assert_eq!(state.agent_index, 1);
    }

    #[test]
    fn navigation_clamps_at_list_edges() {
        let mut state = state_with_data();
        state.move_up();
        assert_eq!(state.agent_index, 0);
        state.move_down();
        assert_eq!(state.agent_index, 1);
        state.move_down();
        assert_eq!(state.agent_index, 1);
        state.cycle_focus();
        assert_eq!(state.focus, Focus::Conversations);
        state.cycle_focus();
        assert_eq!(state.focus, Focus::Agents);
    }

    #[test]
    fn input_is_editable_and_cancellable() {
        let mut state = state_with_data();
        state.begin_input(InputMode::NewAgent);
        state.push_char('W');
        state.push_char('x');
        state.pop_char();
        assert_eq!(state.input, "W");
        state.cancel_input();
        assert_eq!(state.input_mode, InputMode::None);
        assert!(state.input.is_empty());
    }

    #[test]
    fn creating_an_agent_and_conversation_updates_the_lists() {
        let mut state = state_with_data();
        state.begin_input(InputMode::NewAgent);
        for character in "Third".chars() {
            state.push_char(character);
        }
        assert!(state.submit_input().is_none());
        assert_eq!(state.agents.len(), 3);
        assert_eq!(state.selected_agent().unwrap().name, "Third");

        state.begin_input(InputMode::NewConversation);
        for character in "New chat".chars() {
            state.push_char(character);
        }
        assert!(state.submit_input().is_none());
        assert_eq!(state.conversations.len(), 1);
        assert_eq!(state.conversations[0].title, "New chat");
    }

    #[test]
    fn sending_a_message_returns_the_run_request() {
        let mut state = state_with_data();
        state.begin_input(InputMode::Message);
        for character in "hi".chars() {
            state.push_char(character);
        }
        let request = state.submit_input().expect("run request");
        assert_eq!(request.agent_id, state.selected_agent().unwrap().id);
        assert_eq!(
            request.conversation_id,
            state.selected_conversation().unwrap().id
        );
        assert!(state.running);
        assert_eq!(state.messages.len(), 2);
    }

    #[test]
    fn provider_toggle_defaults_to_local_ollama_and_back() {
        let mut state = state_with_data();
        assert_eq!(state.settings.provider.kind, ProviderKind::Demo);
        state.toggle_provider();
        assert_eq!(state.settings.provider.kind, ProviderKind::OpenAiCompatible);
        assert!(state.settings.provider.base_url.is_some());
        assert!(state.settings.provider.model.is_some());
        state.toggle_provider();
        assert_eq!(state.settings.provider.kind, ProviderKind::Demo);
    }

    #[test]
    fn streaming_deltas_only_apply_to_the_selected_conversation() {
        let mut state = state_with_data();
        let selected = state.selected_conversation().unwrap().id;
        state.apply_delta(selected, "hello ");
        state.apply_delta(selected, "world");
        assert_eq!(state.streaming, "hello world");
        state.apply_delta(ConversationId::new(), "ignored");
        assert_eq!(state.streaming, "hello world");
        state.finish_run(None);
        assert!(!state.running);
        assert!(state.streaming.is_empty());
    }

    #[test]
    fn demo_run_reloads_messages_after_completion() {
        let mut state = state_with_data();
        state.begin_input(InputMode::Message);
        for character in "hello".chars() {
            state.push_char(character);
        }
        let request = state.submit_input().expect("run request");
        let reply = state
            .workbench
            .run_agent(
                request.agent_id,
                request.conversation_id,
                &wor_app::DemoProvider,
            )
            .unwrap();
        assert!(reply.content.starts_with("[demo]"));
        state.finish_run(None);
        assert_eq!(state.messages.last().unwrap().content, reply.content);
    }
}
