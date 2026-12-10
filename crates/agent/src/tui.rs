use std::sync::{Arc, Mutex, mpsc};

use crate::permission::Approver;

pub enum ControlEvent {
    Answer(String),
    Error(String),
    Approval { tool: String, args: String },
    Idle,
}

/// Blocks the worker thread until the TUI sends an approval decision.
pub struct PendingApprover {
    events: mpsc::Sender<ControlEvent>,
    pending: Arc<Mutex<Option<mpsc::Sender<bool>>>>,
}

impl PendingApprover {
    pub fn new(
        events: mpsc::Sender<ControlEvent>,
        pending: Arc<Mutex<Option<mpsc::Sender<bool>>>>,
    ) -> Self {
        Self { events, pending }
    }
}

impl Approver for PendingApprover {
    fn approve(&self, tool: &str, args: &str) -> bool {
        let (tx, rx) = mpsc::channel();
        *self.pending.lock().unwrap() = Some(tx);
        if self
            .events
            .send(ControlEvent::Approval { tool: tool.to_string(), args: args.to_string() })
            .is_err()
        {
            return false;
        }
        rx.recv().unwrap_or(false)
    }
}

/// Render the old/new sides of an apply_patch for the diff pane.
pub fn diff_preview(tool: &str, args: &str) -> Option<String> {
    if tool != "apply_patch" {
        return None;
    }
    let (path, rest) = args.split_once('\n')?;
    let (old, new) = rest.split_once("\n---\n")?;
    Some(format!(
        "{path}\n- {}\n+ {}",
        old.replace('\n', "\n- "),
        new.replace('\n', "\n+ ")
    ))
}

use std::path::PathBuf;

use ratatui::Frame;
use ratatui::layout::{Constraint, Direction, Layout, Rect};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Clear, Paragraph, Wrap};

pub struct App {
    pub messages: Vec<(String, String)>,
    pub input: String,
    pub scroll: u16,
    pub auto_scroll: bool,
    pub running: bool,
    pub approval: Option<(String, String)>,
    pub diff: String,
    pub streaming: String,
    pub last_tool: String,
    pub status: String,
    pub model: String,
    pub mode: String,
    pub session: PathBuf,
    pub root: PathBuf,
}

impl App {
    pub fn new(model: String, mode: String, session: PathBuf, root: PathBuf) -> Self {
        Self {
            messages: vec![(
                "system".to_string(),
                "wor-harness — coding agent. Enter to run, Esc to quit, y/n for approvals.".to_string(),
            )],
            input: String::new(),
            scroll: 0,
            auto_scroll: true,
            running: false,
            approval: None,
            diff: String::new(),
            streaming: String::new(),
            last_tool: String::new(),
            status: "ready".to_string(),
            model,
            mode,
            session,
            root,
        }
    }

    pub fn push(&mut self, role: &str, text: impl Into<String>) {
        self.messages.push((role.to_string(), text.into()));
        self.auto_scroll = true;
    }

    pub fn on_delta(&mut self, text: &str) {
        self.streaming.push_str(text);
        self.auto_scroll = true;
    }

    pub fn on_tool_call(&mut self, name: &str, args: &str) {
        if let Some(diff) = diff_preview(name, args) {
            self.diff = diff;
        }
        self.streaming.clear();
        self.last_tool = name.to_string();
        self.push("tool", format!("→ {name} {}", args.replace('\n', "\\n")));
        self.status = format!("running {name}");
    }

    pub fn on_tool_result(&mut self, text: &str) {
        if self.last_tool == "git_diff" || (self.diff.is_empty() && text.contains("patched ")) {
            self.diff = text.to_string();
        }
        self.push("tool", format!("← {text}"));
    }

    pub fn on_answer(&mut self, text: &str) {
        self.running = false;
        self.status = "ready".to_string();
        self.streaming.clear();
        self.push("agent", text);
    }

    pub fn on_error(&mut self, text: &str) {
        self.running = false;
        self.status = "error".to_string();
        self.streaming.clear();
        self.push("error", text);
    }

    pub fn on_approval(&mut self, tool: &str, args: &str) {
        self.status = "approval required".to_string();
        self.approval = Some((tool.to_string(), args.to_string()));
    }

    pub fn text(&self) -> Text<'static> {
        let mut lines: Vec<Line<'static>> = Vec::new();
        for (role, message) in &self.messages {
            let (label, color) = match role.as_str() {
                "you" => ("you> ", Color::Yellow),
                "agent" => ("agent> ", Color::Green),
                "tool" => ("tool> ", Color::Cyan),
                "error" => ("error> ", Color::Red),
                _ => ("sys> ", Color::DarkGray),
            };
            for (i, part) in message.lines().enumerate() {
                if i == 0 {
                    lines.push(Line::from(vec![
                        Span::styled(label, Style::default().fg(color).add_modifier(Modifier::BOLD)),
                        Span::raw(part.to_string()),
                    ]));
                } else {
                    lines.push(Line::from(part.to_string()));
                }
            }
            lines.push(Line::from(""));
        }
        if !self.streaming.is_empty() {
            for (i, part) in self.streaming.lines().enumerate() {
                if i == 0 {
                    lines.push(Line::from(vec![
                        Span::styled(
                            "agent> ",
                            Style::default().fg(Color::Green).add_modifier(Modifier::BOLD),
                        ),
                        Span::raw(part.to_string()),
                    ]));
                } else {
                    lines.push(Line::from(part.to_string()));
                }
            }
            lines.push(Line::from(""));
        }
        Text::from(lines)
    }

    pub fn total_lines(&self, width: u16) -> u16 {
        let width = width.max(1) as usize;
        let mut count = 0usize;
        for (_, message) in &self.messages {
            for line in message.lines() {
                count += line.chars().count() / width + 1;
            }
            count += 1;
        }
        if !self.streaming.is_empty() {
            for line in self.streaming.lines() {
                count += line.chars().count() / width + 1;
            }
            count += 1;
        }
        count.min(u16::MAX as usize) as u16
    }
}

fn centered(percent_x: u16, percent_y: u16, area: Rect) -> Rect {
    let vertical = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Percentage((100 - percent_y) / 2),
            Constraint::Percentage(percent_y),
            Constraint::Percentage((100 - percent_y) / 2),
        ])
        .split(area);
    Layout::default()
        .direction(Direction::Horizontal)
        .constraints([
            Constraint::Percentage((100 - percent_x) / 2),
            Constraint::Percentage(percent_x),
            Constraint::Percentage((100 - percent_x) / 2),
        ])
        .split(vertical[1])[1]
}

pub fn draw(frame: &mut Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(5),
            Constraint::Length(3),
            Constraint::Length(1),
        ])
        .split(frame.area());

    let header = Paragraph::new(format!(
        "root: {} | model: {} | mode: {} | {}",
        app.root.display(),
        app.model,
        app.mode,
        app.status
    ))
    .block(Block::default().borders(Borders::ALL).title(" wor-harness "));
    frame.render_widget(header, chunks[0]);

    let main = Layout::default()
        .direction(Direction::Horizontal)
        .constraints(if app.diff.is_empty() {
            [Constraint::Percentage(100), Constraint::Percentage(0)]
        } else {
            [Constraint::Percentage(62), Constraint::Percentage(38)]
        })
        .split(chunks[1]);

    let mut chat = Paragraph::new(app.text())
        .block(Block::default().borders(Borders::ALL).title(" chat "))
        .wrap(Wrap { trim: false });
    if app.auto_scroll {
        let inner = main[0].height.saturating_sub(2);
        app.scroll = app.total_lines(main[0].width.saturating_sub(2)).saturating_sub(inner);
    }
    chat = chat.scroll((app.scroll, 0));
    frame.render_widget(chat, main[0]);

    if !app.diff.is_empty() {
        let diff = Paragraph::new(app.diff.as_str())
            .block(Block::default().borders(Borders::ALL).title(" diff "))
            .wrap(Wrap { trim: false });
        frame.render_widget(diff, main[1]);
    }

    let input = Paragraph::new(app.input.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title(if app.running { " running… " } else { " task (Enter) " })
            .border_style(Style::default().fg(Color::Yellow)),
    );
    frame.render_widget(input, chunks[2]);

    let session = Paragraph::new(format!(
        "session: {} | Ctrl+C/Esc quit",
        app.session.display()
    ))
    .style(Style::default().fg(Color::DarkGray));
    frame.render_widget(session, chunks[3]);

    if let Some((tool, args)) = &app.approval {
        let area = centered(70, 40, frame.area());
        frame.render_widget(Clear, area);
        let body = format!("{tool}\n\n{args}\n\n[y] allow   [n] deny");
        let modal = Paragraph::new(body)
            .block(
                Block::default()
                    .borders(Borders::ALL)
                    .title(" permission required ")
                    .border_style(Style::default().fg(Color::Red)),
            )
            .wrap(Wrap { trim: false });
        frame.render_widget(modal, area);
    }
}
