//! Rendering for the terminal workbench.

use ratatui::Frame;
use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Modifier, Style};
use ratatui::text::{Line, Text};
use ratatui::widgets::{Block, List, ListItem, ListState, Paragraph, Wrap};

use super::state::{AppState, Focus, InputMode};

/// Draw one frame.
pub fn draw(frame: &mut Frame<'_>, state: &AppState) {
    let areas = Layout::vertical([
        Constraint::Length(1),
        Constraint::Min(5),
        Constraint::Length(3),
        Constraint::Length(1),
    ])
    .split(frame.area());

    let activity = if state.running { "running…" } else { "idle" };
    frame.render_widget(
        Paragraph::new(Line::from(format!(
            "WOR Workbench  ·  provider: {}  ·  {}",
            state.provider_label(),
            activity
        ))),
        areas[0],
    );

    let panes = Layout::horizontal([
        Constraint::Percentage(26),
        Constraint::Percentage(26),
        Constraint::Percentage(48),
    ])
    .split(areas[1]);

    let agents: Vec<ListItem> = state
        .agents
        .iter()
        .map(|agent| ListItem::new(agent.name.clone()))
        .collect();
    let mut agent_state = ListState::default().with_selected(Some(state.agent_index));
    let agent_list = List::new(agents)
        .block(Block::bordered().title("Agents"))
        .highlight_style(highlight(state.focus == Focus::Agents));
    frame.render_stateful_widget(agent_list, panes[0], &mut agent_state);

    let conversations: Vec<ListItem> = state
        .conversations
        .iter()
        .map(|conversation| ListItem::new(conversation.title.clone()))
        .collect();
    let mut conversation_state = ListState::default().with_selected(Some(state.conversation_index));
    let conversation_list = List::new(conversations)
        .block(
            Block::bordered().title(
                state
                    .selected_agent()
                    .map(|agent| format!("Conversations · {}", agent.name))
                    .unwrap_or_else(|| "Conversations".into()),
            ),
        )
        .highlight_style(highlight(state.focus == Focus::Conversations));
    frame.render_stateful_widget(conversation_list, panes[1], &mut conversation_state);

    let title = state
        .selected_conversation()
        .map(|conversation| format!("Chat · {}", conversation.title))
        .unwrap_or_else(|| "Chat".into());
    let mut lines = Vec::new();
    for message in &state.messages {
        let role = match message.role {
            wor_models::Role::User => "you",
            wor_models::Role::Assistant => "assistant",
            wor_models::Role::System => "system",
            wor_models::Role::Tool => "tool",
        };
        lines.push(Line::from(format!("{role}: {}", message.content)));
        lines.push(Line::from(""));
    }
    if !state.streaming.is_empty() {
        lines.push(Line::from(format!("assistant: {}▌", state.streaming)));
    }
    if lines.is_empty() {
        lines.push(Line::from("No messages yet. Press i to write one."));
    }
    frame.render_widget(
        Paragraph::new(Text::from(lines))
            .block(Block::bordered().title(title))
            .wrap(Wrap { trim: false }),
        panes[2],
    );

    let (prompt, hint) = match state.input_mode {
        InputMode::None => (
            "> ",
            "i: message  a: agent  c: conversation  p: provider  Tab: focus  q: quit",
        ),
        InputMode::NewAgent => ("new agent name> ", "Enter: create  Esc: cancel"),
        InputMode::NewConversation => ("new conversation> ", "Enter: create  Esc: cancel"),
        InputMode::Message => ("message> ", "Enter: send  Esc: cancel"),
    };
    frame.render_widget(
        Paragraph::new(format!("{prompt}{}", state.input)).block(Block::bordered().title(hint)),
        areas[2],
    );

    frame.render_widget(Paragraph::new(state.status.clone()), areas[3]);
}

fn highlight(focused: bool) -> Style {
    if focused {
        Style::new().add_modifier(Modifier::REVERSED)
    } else {
        Style::new().add_modifier(Modifier::BOLD)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;
    use wor_app::Workbench;

    #[test]
    fn renders_lists_messages_and_status() {
        let workbench = Arc::new(Workbench::in_memory().unwrap());
        let agent = workbench.create_agent("Writer", "").unwrap();
        let conversation = workbench
            .create_conversation(agent.id, "First chat")
            .unwrap();
        workbench
            .append_message(conversation.id, wor_models::Role::User, "hello there")
            .unwrap();
        let state = AppState::new(workbench).unwrap();

        let backend = ratatui::backend::TestBackend::new(100, 30);
        let mut terminal = ratatui::Terminal::new(backend).unwrap();
        terminal.draw(|frame| draw(frame, &state)).unwrap();

        let text: String = terminal
            .backend()
            .buffer()
            .content
            .iter()
            .map(|cell| cell.symbol())
            .collect();
        assert!(text.contains("Agents"));
        assert!(text.contains("Writer"));
        assert!(text.contains("First chat"));
        assert!(text.contains("hello there"));
        assert!(text.contains("provider: demo"));
    }
}
