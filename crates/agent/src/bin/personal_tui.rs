use std::io;
use std::path::PathBuf;
use std::time::Duration;

use anyhow::Result;
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::CrosstermBackend;
use ratatui::layout::{Constraint, Direction, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span, Text};
use ratatui::widgets::{Block, Borders, Paragraph, Wrap};
use wor_agent::{AgentConfig, PersonalAgent};

/// Full-screen TUI for the personal agent.
#[derive(Parser, Debug)]
#[command(name = "personal_tui", version, about = "Personal agent TUI")]
struct Args {
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value = "runs/notes.jsonl")]
    notes: PathBuf,
    #[arg(long, default_value = "local")]
    user: String,
    #[arg(long)]
    classifier: Option<PathBuf>,
    #[arg(long)]
    allow_shell: bool,
    #[arg(long, default_value = ".")]
    shell_root: PathBuf,
    #[arg(long)]
    allow_code: bool,
    #[arg(long, default_value = ".")]
    code_root: PathBuf,
}

struct App {
    messages: Vec<(String, String)>,
    input: String,
    auto_scroll: bool,
    scroll: u16,
}

impl App {
    fn new() -> Self {
        Self {
            messages: vec![(
                "agent".to_string(),
                "personal agent — local-first. /help สำหรับคำสั่ง, Esc เพื่อออก".to_string(),
            )],
            input: String::new(),
            auto_scroll: true,
            scroll: 0,
        }
    }

    fn text(&self) -> Text<'static> {
        let mut lines: Vec<Line<'static>> = Vec::new();
        for (role, message) in &self.messages {
            let (label, color) = if role == "you" {
                ("you> ", Color::Yellow)
            } else {
                ("agent> ", Color::Green)
            };
            for (i, part) in message.lines().enumerate() {
                if i == 0 {
                    lines.push(Line::from(vec![
                        Span::styled(
                            label,
                            Style::default().fg(color).add_modifier(Modifier::BOLD),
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
}

fn total_lines(app: &App, width: u16) -> u16 {
    let width = width.max(1) as usize;
    let mut lines = 0usize;
    for (_, message) in &app.messages {
        for line in message.lines() {
            lines += line.chars().count() / width + 1;
        }
        lines += 1;
    }
    lines.min(u16::MAX as usize) as u16
}

fn draw(frame: &mut ratatui::Frame, app: &mut App) {
    let chunks = Layout::default()
        .direction(Direction::Vertical)
        .constraints([
            Constraint::Length(3),
            Constraint::Min(3),
            Constraint::Length(3),
        ])
        .split(frame.area());

    let header = Paragraph::new(" Personal AI Agentic ").block(
        Block::default()
            .borders(Borders::ALL)
            .title(" wor ")
            .border_style(Style::default().fg(Color::Cyan)),
    );
    frame.render_widget(header, chunks[0]);

    let text = app.text();
    let mut paragraph = Paragraph::new(text)
        .block(Block::default().borders(Borders::ALL).title(" chat "))
        .wrap(Wrap { trim: false });
    if app.auto_scroll {
        let inner = chunks[1].height.saturating_sub(2);
        let total = total_lines(app, chunks[1].width.saturating_sub(2));
        app.scroll = total.saturating_sub(inner);
    }
    paragraph = paragraph.scroll((app.scroll, 0));
    frame.render_widget(paragraph, chunks[1]);

    let input = Paragraph::new(app.input.as_str()).block(
        Block::default()
            .borders(Borders::ALL)
            .title(" you (Enter to send) ")
            .border_style(Style::default().fg(Color::Yellow)),
    );
    frame.render_widget(input, chunks[2]);
}

fn run_ui(args: Args) -> Result<()> {
    let config = AgentConfig {
        facts: args.facts,
        sentences: args.sentences,
        notes: args.notes,
        user: args.user,
        classifier: args.classifier,
        transcript: Some(PathBuf::from("runs/transcript.jsonl")),
        shell_root: if args.allow_shell {
            Some(args.shell_root)
        } else {
            None
        },
        code_root: if args.allow_code {
            Some(args.code_root)
        } else {
            None
        },
        api: None,
        client: None,
    };
    let mut agent = PersonalAgent::new(config)?;
    let mut app = App::new();

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = (|| -> Result<()> {
        loop {
            terminal.draw(|frame| draw(frame, &mut app))?;
            if event::poll(Duration::from_millis(100))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    match key.code {
                        KeyCode::Esc => break,
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                            break;
                        }
                        KeyCode::Enter => {
                            let input = app.input.trim().to_string();
                            if input.is_empty() {
                                continue;
                            }
                            app.input.clear();
                            app.messages.push(("you".to_string(), input.clone()));
                            let reply = match agent.respond(&input) {
                                Ok(reply) => reply,
                                Err(err) => format!("error: {err}"),
                            };
                            app.messages.push(("agent".to_string(), reply));
                            app.auto_scroll = true;
                        }
                        KeyCode::Backspace => {
                            app.input.pop();
                        }
                        KeyCode::Char(c) => app.input.push(c),
                        KeyCode::Up => {
                            app.auto_scroll = false;
                            app.scroll = app.scroll.saturating_sub(1);
                        }
                        KeyCode::Down => {
                            app.auto_scroll = false;
                            app.scroll = app.scroll.saturating_add(1);
                        }
                        KeyCode::PageUp => {
                            app.auto_scroll = false;
                            app.scroll = app.scroll.saturating_sub(10);
                        }
                        KeyCode::PageDown => {
                            app.auto_scroll = false;
                            app.scroll = app.scroll.saturating_add(10);
                        }
                        _ => {}
                    }
                }
            }
        }
        Ok(())
    })();

    disable_raw_mode()?;
    execute!(terminal.backend_mut(), LeaveAlternateScreen)?;
    terminal.show_cursor()?;
    result
}

fn main() -> Result<()> {
    let args = Args::parse();
    run_ui(args)
}
