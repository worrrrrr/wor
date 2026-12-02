//! Native desktop workbench built with egui/eframe.
//!
//! The UI is presentation only. Every read and write goes through the shared
//! `wor_app::Workbench`, so Desktop, TUI, and Web use the same data and rules.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use wor_app::{AppError, Workbench, create_provider};
use wor_models::{
    Agent, AgentId, AppEvent, AppSettings, Conversation, ConversationId, Message, ProviderKind,
    Role,
};

/// Request to run the selected agent after a message was appended.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RunRequest {
    pub agent_id: AgentId,
    pub conversation_id: ConversationId,
}

/// UI state and the application operations it exposes.
pub struct DesktopState {
    pub workbench: Arc<Workbench>,
    pub agents: Vec<Agent>,
    pub conversations: Vec<Conversation>,
    pub messages: Vec<Message>,
    pub selected_agent: Option<AgentId>,
    pub selected_conversation: Option<ConversationId>,
    pub agent_name: String,
    pub conversation_title: String,
    pub message_input: String,
    pub status: String,
    pub running: bool,
    pub streaming: String,
    pub settings: AppSettings,
    pub base_url_input: String,
    pub model_input: String,
}

impl DesktopState {
    /// Load agents, settings, and the first agent's conversations.
    pub fn new(workbench: Arc<Workbench>) -> Result<Self, AppError> {
        let settings = workbench.settings()?;
        let mut state = Self {
            workbench,
            agents: Vec::new(),
            conversations: Vec::new(),
            messages: Vec::new(),
            selected_agent: None,
            selected_conversation: None,
            agent_name: String::new(),
            conversation_title: String::new(),
            message_input: String::new(),
            status: String::new(),
            running: false,
            streaming: String::new(),
            base_url_input: settings.provider.base_url.clone().unwrap_or_default(),
            model_input: settings.provider.model.clone().unwrap_or_default(),
            settings,
        };
        state.refresh_agents();
        Ok(state)
    }

    /// Reload agents and keep the selection when possible.
    pub fn refresh_agents(&mut self) {
        match self.workbench.list_agents() {
            Ok(agents) => {
                self.agents = agents;
                if self
                    .selected_agent
                    .is_none_or(|id| !self.agents.iter().any(|agent| agent.id == id))
                {
                    self.selected_agent = self.agents.first().map(|agent| agent.id);
                }
                self.refresh_conversations();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Reload conversations for the selected agent.
    pub fn refresh_conversations(&mut self) {
        let Some(agent_id) = self.selected_agent else {
            self.conversations.clear();
            self.messages.clear();
            return;
        };
        match self.workbench.list_conversations(Some(agent_id)) {
            Ok(conversations) => {
                self.conversations = conversations;
                if self
                    .selected_conversation
                    .is_none_or(|id| !self.conversations.iter().any(|item| item.id == id))
                {
                    self.selected_conversation = self.conversations.first().map(|item| item.id);
                }
                self.refresh_messages();
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Reload messages for the selected conversation.
    pub fn refresh_messages(&mut self) {
        let Some(conversation_id) = self.selected_conversation else {
            self.messages.clear();
            return;
        };
        match self.workbench.list_messages(conversation_id) {
            Ok(messages) => self.messages = messages,
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Select an agent and reload its conversations.
    pub fn select_agent(&mut self, id: AgentId) {
        self.selected_agent = Some(id);
        self.selected_conversation = None;
        self.refresh_conversations();
    }

    /// Select a conversation and reload its messages.
    pub fn select_conversation(&mut self, id: ConversationId) {
        self.selected_conversation = Some(id);
        self.refresh_messages();
    }

    /// Create an agent from the inline name field.
    pub fn create_agent(&mut self) {
        let name = self.agent_name.trim();
        if name.is_empty() {
            self.status = "Agent name cannot be empty".into();
            return;
        }
        match self.workbench.create_agent(name, "") {
            Ok(agent) => {
                self.agent_name.clear();
                self.selected_agent = Some(agent.id);
                self.refresh_agents();
                self.status = format!("Created agent {}", agent.name);
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Create a conversation for the selected agent.
    pub fn create_conversation(&mut self) {
        let Some(agent_id) = self.selected_agent else {
            self.status = "Create or select an agent first".into();
            return;
        };
        let title = self.conversation_title.trim();
        if title.is_empty() {
            self.status = "Conversation title cannot be empty".into();
            return;
        }
        match self.workbench.create_conversation(agent_id, title) {
            Ok(conversation) => {
                self.conversation_title.clear();
                self.selected_conversation = Some(conversation.id);
                self.refresh_conversations();
                self.select_conversation(conversation.id);
                self.status = format!("Created conversation {}", conversation.title);
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Append the typed message and return the run request when successful.
    pub fn send_message(&mut self) -> Option<RunRequest> {
        let Some(conversation_id) = self.selected_conversation else {
            self.status = "Create or select a conversation first".into();
            return None;
        };
        let Some(agent_id) = self.selected_agent else {
            self.status = "Select an agent first".into();
            return None;
        };
        let content = self.message_input.trim();
        if content.is_empty() {
            self.status = "Message cannot be empty".into();
            return None;
        }
        match self
            .workbench
            .append_message(conversation_id, Role::User, content)
        {
            Ok(_) => {
                self.message_input.clear();
                self.streaming.clear();
                self.running = true;
                self.status = "Waiting for the model…".into();
                self.refresh_messages();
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

    /// Store provider settings edited in the UI.
    pub fn apply_provider(&mut self) {
        let mut settings = self.settings.clone();
        settings.provider.base_url = normalize_optional(&self.base_url_input);
        settings.provider.model = normalize_optional(&self.model_input);
        match self.workbench.update_settings(&settings) {
            Ok(stored) => {
                self.settings = stored;
                self.status = format!("Provider: {}", self.provider_label());
            }
            Err(error) => self.status = error.to_string(),
        }
    }

    /// Set the provider kind and persist it.
    pub fn set_provider_kind(&mut self, kind: ProviderKind) {
        self.settings.provider.kind = kind;
        if kind == ProviderKind::OpenAiCompatible {
            if self.base_url_input.trim().is_empty() {
                self.base_url_input = "http://127.0.0.1:11434/v1".into();
            }
            if self.model_input.trim().is_empty() {
                self.model_input = "lfm3:1.7b".into();
            }
        }
        self.apply_provider();
    }

    /// Human-readable provider description.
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

    /// Apply a streamed delta only when it belongs to the open conversation.
    pub fn apply_delta(&mut self, conversation_id: ConversationId, delta: &str) {
        if self.selected_conversation == Some(conversation_id) {
            self.streaming.push_str(delta);
        }
    }

    /// Apply a background run result.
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
}

fn normalize_optional(value: &str) -> Option<String> {
    let value = value.trim();
    if value.is_empty() {
        None
    } else {
        Some(value.to_string())
    }
}

/// eframe application wrapper.
pub struct WorkbenchApp {
    state: DesktopState,
    events: Receiver<AppEvent>,
    results: Receiver<Result<(), String>>,
    results_sender: Sender<Result<(), String>>,
    cancel: Arc<AtomicBool>,
}

impl WorkbenchApp {
    /// Build the application, opening the shared database.
    pub fn new() -> Result<Self, AppError> {
        let path = std::env::var("WOR_DB_PATH").unwrap_or_else(|_| "wor.sqlite3".into());
        let workbench = Arc::new(Workbench::open(path)?);
        let events = workbench.subscribe();
        let (results_sender, results) = channel();
        Ok(Self {
            state: DesktopState::new(workbench)?,
            events,
            results,
            results_sender,
            cancel: Arc::new(AtomicBool::new(false)),
        })
    }

    fn start_run(&mut self, request: RunRequest) {
        let provider = match create_provider(&self.state.settings) {
            Ok(provider) => provider,
            Err(error) => {
                self.state.running = false;
                self.state.status = error.to_string();
                return;
            }
        };
        self.cancel.store(false, Ordering::Relaxed);
        let workbench = Arc::clone(&self.state.workbench);
        let sender = self.results_sender.clone();
        let cancel = Arc::clone(&self.cancel);
        let outcome = std::thread::spawn(move || {
            let result = workbench
                .run_agent_cancellable(
                    request.agent_id,
                    request.conversation_id,
                    provider.as_ref(),
                    &cancel,
                )
                .map(|_| ())
                .map_err(|error| error.to_string());
            let _ = sender.send(result);
        });
        let _ = outcome;
    }

    fn drain_background(&mut self) {
        while let Ok(event) = self.events.try_recv() {
            if let AppEvent::AssistantDelta {
                conversation_id,
                delta,
            } = event
            {
                self.state.apply_delta(conversation_id, &delta);
            }
        }
        while let Ok(result) = self.results.try_recv() {
            self.state.finish_run(result.err());
        }
    }
}

impl eframe::App for WorkbenchApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.drain_background();
        if self.state.running {
            ui.ctx().request_repaint_after(Duration::from_millis(100));
        }

        egui::Panel::top("provider").show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.heading("WOR");
                ui.separator();
                let mut kind = self.state.settings.provider.kind;
                egui::ComboBox::from_id_salt("provider-kind")
                    .selected_text(match kind {
                        ProviderKind::Demo => "Demo",
                        ProviderKind::OpenAiCompatible => "OpenAI-compatible",
                    })
                    .show_ui(ui, |ui| {
                        ui.selectable_value(&mut kind, ProviderKind::Demo, "Demo");
                        ui.selectable_value(
                            &mut kind,
                            ProviderKind::OpenAiCompatible,
                            "OpenAI-compatible",
                        );
                    });
                if kind != self.state.settings.provider.kind {
                    self.state.set_provider_kind(kind);
                }
                if kind == ProviderKind::OpenAiCompatible {
                    ui.label("Base URL");
                    ui.text_edit_singleline(&mut self.state.base_url_input);
                    ui.label("Model");
                    ui.text_edit_singleline(&mut self.state.model_input);
                    if ui.button("Apply").clicked() {
                        self.state.apply_provider();
                    }
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if self.state.running && ui.button("Cancel").clicked() {
                        self.cancel.store(true, Ordering::Relaxed);
                        self.state.status = "Cancelling…".into();
                    }
                    ui.label(if self.state.running {
                        "running…"
                    } else {
                        "idle"
                    });
                });
            });
        });

        egui::Panel::left("agents")
            .resizable(true)
            .default_size(220.0)
            .show(ui, |ui| {
                ui.heading("Agents");
                egui::ScrollArea::vertical()
                    .id_salt("agents-scroll")
                    .max_height(260.0)
                    .show(ui, |ui| {
                        let mut requested = None;
                        for agent in &self.state.agents {
                            let selected = Some(agent.id) == self.state.selected_agent;
                            if ui.selectable_label(selected, &agent.name).clicked() {
                                requested = Some(agent.id);
                            }
                        }
                        if let Some(id) = requested {
                            self.state.select_agent(id);
                        }
                        if self.state.agents.is_empty() {
                            ui.label("No agents yet.");
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.state.agent_name);
                    if ui.button("Add").clicked() {
                        self.state.create_agent();
                    }
                });
                ui.separator();
                ui.heading("Conversations");
                egui::ScrollArea::vertical()
                    .id_salt("conversations-scroll")
                    .show(ui, |ui| {
                        let mut requested = None;
                        for conversation in &self.state.conversations {
                            let selected =
                                Some(conversation.id) == self.state.selected_conversation;
                            if ui.selectable_label(selected, &conversation.title).clicked() {
                                requested = Some(conversation.id);
                            }
                        }
                        if let Some(id) = requested {
                            self.state.select_conversation(id);
                        }
                        if self.state.conversations.is_empty() {
                            ui.label("No conversations yet.");
                        }
                    });
                ui.separator();
                ui.horizontal(|ui| {
                    ui.text_edit_singleline(&mut self.state.conversation_title);
                    if ui.button("New").clicked() {
                        self.state.create_conversation();
                    }
                });
            });

        egui::CentralPanel::default().show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("messages-scroll")
                .stick_to_bottom(true)
                .max_height(ui.available_height() - 60.0)
                .show(ui, |ui| {
                    for message in &self.state.messages {
                        let role = match message.role {
                            Role::User => "You",
                            Role::Assistant => "Assistant",
                            Role::System => "System",
                            Role::Tool => "Tool",
                        };
                        ui.label(egui::RichText::new(role).strong());
                        ui.label(&message.content);
                        ui.separator();
                    }
                    if !self.state.streaming.is_empty() {
                        ui.label(egui::RichText::new("Assistant").strong());
                        ui.label(format!("{}▌", self.state.streaming));
                    }
                    if self.state.messages.is_empty() && self.state.streaming.is_empty() {
                        ui.label("No messages yet. Write one below.");
                    }
                });
            ui.separator();
            ui.horizontal(|ui| {
                let response = ui.add_sized(
                    [ui.available_width() - 90.0, 28.0],
                    egui::TextEdit::singleline(&mut self.state.message_input).hint_text("Message"),
                );
                let submitted =
                    response.lost_focus() && ui.input(|input| input.key_pressed(egui::Key::Enter));
                if (ui.button("Send").clicked() || submitted)
                    && let Some(request) = self.state.send_message()
                {
                    self.start_run(request);
                }
            });
            ui.label(&self.state.status);
        });
    }
}

/// Run the native desktop application.
pub fn run() -> eframe::Result<()> {
    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default().with_inner_size([1000.0, 700.0]),
        ..Default::default()
    };
    eframe::run_native(
        "WOR Workbench",
        options,
        Box::new(|_cc| {
            let app = WorkbenchApp::new()
                .map_err(|error| Box::new(error) as Box<dyn std::error::Error + Send + Sync>)?;
            Ok(Box::new(app))
        }),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn state_with_data() -> DesktopState {
        let workbench = Arc::new(Workbench::in_memory().unwrap());
        let agent = workbench.create_agent("Writer", "").unwrap();
        let conversation = workbench.create_conversation(agent.id, "Chat").unwrap();
        workbench
            .append_message(conversation.id, Role::User, "hello")
            .unwrap();
        DesktopState::new(workbench).unwrap()
    }

    #[test]
    fn loads_agents_conversations_and_messages() {
        let state = state_with_data();
        assert_eq!(state.agents.len(), 1);
        assert_eq!(state.conversations.len(), 1);
        assert_eq!(state.messages.len(), 1);
        assert_eq!(state.selected_agent, Some(state.agents[0].id));
        assert_eq!(state.selected_conversation, Some(state.conversations[0].id));
    }

    #[test]
    fn creates_agents_and_conversations_inline() {
        let mut state = state_with_data();
        state.agent_name = "Editor".into();
        state.create_agent();
        assert_eq!(state.agents.len(), 2);
        assert_eq!(state.selected_agent, Some(state.agents[1].id));

        state.conversation_title = "Draft".into();
        state.create_conversation();
        assert_eq!(state.conversations.len(), 1);
        assert_eq!(state.conversations[0].title, "Draft");
    }

    #[test]
    fn sending_a_message_returns_a_run_request() {
        let mut state = state_with_data();
        state.message_input = "hi".into();
        let request = state.send_message().expect("run request");
        assert_eq!(request.agent_id, state.selected_agent.unwrap());
        assert_eq!(
            request.conversation_id,
            state.selected_conversation.unwrap()
        );
        assert!(state.running);
        assert_eq!(state.messages.len(), 2);
    }

    #[test]
    fn streamed_deltas_only_apply_to_the_open_conversation() {
        let mut state = state_with_data();
        let open = state.selected_conversation.unwrap();
        state.apply_delta(open, "one ");
        state.apply_delta(open, "two");
        assert_eq!(state.streaming, "one two");
        state.apply_delta(ConversationId::new(), "ignored");
        assert_eq!(state.streaming, "one two");
    }

    #[test]
    fn rejects_invalid_provider_settings() {
        let mut state = state_with_data();
        state.base_url_input = "ftp://example.com".into();
        state.model_input = "model".into();
        state.apply_provider();
        assert!(state.status.contains("invalid input"));
        assert_eq!(state.settings.provider.kind, ProviderKind::Demo);
    }

    #[test]
    fn demo_run_reloads_messages() {
        let mut state = state_with_data();
        state.message_input = "hello".into();
        let request = state.send_message().expect("run request");
        let reply = state
            .workbench
            .run_agent(
                request.agent_id,
                request.conversation_id,
                &wor_app::DemoProvider,
            )
            .unwrap();
        state.finish_run(None);
        assert_eq!(state.messages.last().unwrap().content, reply.content);
    }
}
