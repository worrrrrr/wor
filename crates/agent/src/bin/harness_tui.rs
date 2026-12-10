use std::io::{self, Write};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, mpsc};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::Result;
use clap::Parser;
use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use crossterm::execute;
use crossterm::terminal::{
    EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode, enable_raw_mode,
};
use ratatui::Terminal;
use ratatui::backend::{CrosstermBackend, TestBackend};
use wor_agent::coding::{CodingAgent, CodingEvent};
use wor_agent::permission::{Approver, PermissionMode};
use wor_agent::provider::{ProviderOptions, build as build_provider};
use wor_agent::session::Session;
use wor_agent::tui::{App, ControlEvent, PendingApprover, draw};

/// Full-screen coding harness TUI.
#[derive(Parser, Debug)]
#[command(name = "harness_tui", version, about = "Coding agent TUI with approvals and diff")]
struct Args {
    #[arg(long, default_value = ".")]
    root: PathBuf,
    #[arg(long, default_value = "deepseek")]
    provider: String,
    #[arg(long)]
    model: Option<String>,
    #[arg(long)]
    base_url: Option<String>,
    #[arg(long)]
    api_key: Option<String>,
    #[arg(long, default_value = "ask")]
    mode: String,
    #[arg(long, default_value_t = 20)]
    max_steps: usize,
    #[arg(long, default_value = "runs/harness-session.jsonl")]
    session: PathBuf,
    #[arg(long)]
    resume: bool,
    #[arg(long, default_value_t = 4000)]
    context_budget: usize,
    #[arg(long)]
    mcp_config: Option<PathBuf>,
    /// Render a deterministic frame to stdout and exit (no terminal required)
    #[arg(long)]
    snapshot: bool,
    /// Run one task, then exit (auto-submits without typing)
    #[arg(long)]
    task: Option<String>,
    /// Automatically answer the approval modal with allow (for scripted runs)
    #[arg(long)]
    auto_approve: bool,
    /// Plain-text event transcript
    #[arg(long)]
    transcript: Option<PathBuf>,
    /// How long the approval modal stays visible before auto-approval
    #[arg(long, default_value_t = 800)]
    approval_delay_ms: u64,
}

fn spawn_worker(
    args: &Args,
    client: Arc<dyn wor_client::ChatClient>,
    mode: PermissionMode,
    control: mpsc::Sender<ControlEvent>,
    coding: mpsc::Sender<CodingEvent>,
    approver: Option<Arc<dyn Approver>>,
) -> mpsc::Sender<String> {
    let (task_tx, task_rx) = mpsc::channel::<String>();
    let root = args.root.clone();
    let session = args.session.clone();
    let resume = args.resume;
    let max_steps = args.max_steps;
    let context_budget = args.context_budget;
    let mcp_config = args.mcp_config.clone();
    let control_thread = control.clone();
    thread::spawn(move || {
        let mut agent = match CodingAgent::new(root, client, mode, approver, max_steps) {
            Ok(agent) => {
                let agent = match &mcp_config {
                    Some(path) => match agent.with_mcp_config(path) {
                        Ok(agent) => agent,
                        Err(err) => {
                            let _ = control_thread.send(ControlEvent::Error(err.to_string()));
                            return;
                        }
                    },
                    None => agent,
                };
                agent
                    .with_session(Session::new(session))
                    .with_reporter(coding)
                    .with_context_budget(context_budget)
                    .with_streaming(true)
            }
            Err(err) => {
                let _ = control_thread.send(ControlEvent::Error(err.to_string()));
                return;
            }
        };
        if resume {
            if let Err(err) = agent.resume() {
                let _ = control_thread.send(ControlEvent::Error(err.to_string()));
            }
        }
        while let Ok(task) = task_rx.recv() {
            match agent.run_task(&task) {
                Ok(result) => {
                    let _ = control_thread.send(ControlEvent::Answer(result.answer));
                }
                Err(err) => {
                    let _ = control_thread.send(ControlEvent::Error(err.to_string()));
                }
            }
            let _ = control_thread.send(ControlEvent::Idle);
        }
    });
    task_tx
}

fn append_transcript(path: &Option<PathBuf>, line: &str) {
    let Some(path) = path else { return };
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
        let _ = writeln!(file, "{line}");
    }
}

fn submit(app: &mut App, sender: &mpsc::Sender<String>, task: String) {
    app.push("you", task.clone());
    app.running = true;
    app.status = "thinking".to_string();
    let _ = sender.send(task);
}

fn snapshot() -> Result<()> {
    let mut app = App::new(
        "lfm3:1.7b".into(),
        "ask".into(),
        PathBuf::from("runs/harness-session.jsonl"),
        PathBuf::from("live-demo"),
    );
    app.push("you", "Fix calcmod.py so python test_calc.py passes");
    app.on_tool_call("apply_patch", "calcmod.py\nreturn a - b\n---\nreturn a + b");
    app.on_tool_result("patched calcmod.py");
    app.on_delta("running test_calc.py");
    app.on_approval("run_command", "python test_calc.py");
    let backend = TestBackend::new(110, 34);
    let mut terminal = Terminal::new(backend)?;
    terminal.draw(|frame| draw(frame, &mut app))?;
    let buffer = terminal.backend().buffer();
    let width = buffer.area.width as usize;
    for row in buffer.content().chunks(width) {
        println!(
            "{}",
            row.iter().map(|cell| cell.symbol()).collect::<String>()
        );
    }
    Ok(())
}

fn run(args: Args) -> Result<()> {
    if args.snapshot {
        return snapshot();
    }
    let mode = PermissionMode::parse(&args.mode)
        .ok_or_else(|| anyhow::anyhow!("--mode must be read-only, ask or allow"))?;
    let provider = build_provider(&ProviderOptions {
        provider: args.provider.clone(),
        model: args.model.clone(),
        base_url: args.base_url.clone(),
        api_key: args.api_key.clone(),
    })?;
    let (control_tx, control_rx) = mpsc::channel();
    let (coding_tx, coding_rx) = mpsc::channel();
    let pending = Arc::new(Mutex::new(None));
    let approver: Option<Arc<dyn Approver>> = if mode == PermissionMode::Ask {
        Some(Arc::new(PendingApprover::new(
            control_tx.clone(),
            pending.clone(),
        )))
    } else {
        None
    };
    let task_tx = spawn_worker(
        &args,
        provider.client,
        mode,
        control_tx,
        coding_tx,
        approver,
    );
    let mut app = App::new(
        provider.model,
        args.mode.clone(),
        args.session.clone(),
        args.root.clone(),
    );
    if let Some(task) = args.task.clone() {
        submit(&mut app, &task_tx, task);
    }
    let mut auto_approve_at: Option<Instant> = None;
    let mut streamed = String::new();
    let mut answered = false;
    let mut task_error: Option<String> = None;

    enable_raw_mode()?;
    let mut stdout = io::stdout();
    execute!(stdout, EnterAlternateScreen)?;
    let backend = CrosstermBackend::new(stdout);
    let mut terminal = Terminal::new(backend)?;

    let result = (|| -> Result<()> {
        loop {
            while let Ok(event) = coding_rx.try_recv() {
                match event {
                    CodingEvent::Delta(text) => {
                        streamed.push_str(&text);
                        app.on_delta(&text);
                    }
                    CodingEvent::ToolCall { name, args: tool_args } => {
                        append_transcript(
                            &args.transcript,
                            &format!("tool: {name} {}", tool_args.replace('\n', "\\n")),
                        );
                        app.on_tool_call(&name, &tool_args);
                    }
                    CodingEvent::ToolResult { text } => {
                        append_transcript(&args.transcript, &format!("result: {}", text.replace('\n', "\\n")));
                        app.on_tool_result(&text);
                    }
                }
            }
            while let Ok(event) = control_rx.try_recv() {
                match event {
                    ControlEvent::Answer(answer) => {
                        append_transcript(&args.transcript, &format!("streamed: {}", streamed.replace('\n', "\\n")));
                        append_transcript(&args.transcript, &format!("answer: {}", answer.replace('\n', "\\n")));
                        answered = true;
                        app.on_answer(&answer);
                    }
                    ControlEvent::Error(err) => {
                        append_transcript(&args.transcript, &format!("error: {err}"));
                        task_error = Some(err.clone());
                        app.running = false;
                        app.on_error(&err);
                    }
                    ControlEvent::Approval { tool, args: tool_args } => {
                        append_transcript(&args.transcript, &format!("approval: {tool} {}", tool_args.replace('\n', "\\n")));
                        app.on_approval(&tool, &tool_args);
                        if args.auto_approve {
                            auto_approve_at = Some(
                                Instant::now() + Duration::from_millis(args.approval_delay_ms),
                            );
                        }
                    }
                    ControlEvent::Idle => {
                        app.running = false;
                        if app.approval.is_none() {
                            app.status = "ready".to_string();
                        }
                    }
                }
            }

            if let Some(at) = auto_approve_at {
                if Instant::now() >= at && app.approval.is_some() {
                    if let Some(tx) = pending.lock().unwrap().take() {
                        let _ = tx.send(true);
                    }
                    app.approval = None;
                    app.status = "running".to_string();
                    append_transcript(&args.transcript, "approval: allowed");
                    auto_approve_at = None;
                }
            }

            terminal.draw(|frame| draw(frame, &mut app))?;

            if args.task.is_some()
                && (answered || task_error.is_some())
                && !app.running
                && app.approval.is_none()
            {
                break;
            }

            if event::poll(Duration::from_millis(50))? {
                if let Event::Key(key) = event::read()? {
                    if key.kind != KeyEventKind::Press {
                        continue;
                    }
                    if app.approval.is_some() {
                        match key.code {
                            KeyCode::Char('y') | KeyCode::Enter => {
                                if let Some(tx) = pending.lock().unwrap().take() {
                                    let _ = tx.send(true);
                                }
                                app.approval = None;
                                app.status = "running".to_string();
                            }
                            KeyCode::Char('n') | KeyCode::Esc => {
                                if let Some(tx) = pending.lock().unwrap().take() {
                                    let _ = tx.send(false);
                                }
                                app.approval = None;
                                app.status = "running".to_string();
                            }
                            _ => {}
                        }
                        continue;
                    }
                    match key.code {
                        KeyCode::Esc => break,
                        KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => break,
                        KeyCode::Enter => {
                            let task = app.input.trim().to_string();
                            if task.is_empty() || app.running {
                                continue;
                            }
                            app.input.clear();
                            app.push("you", task.clone());
                            app.running = true;
                            app.status = "thinking".to_string();
                            if task_tx.send(task).is_err() {
                                app.running = false;
                                app.status = "worker stopped".to_string();
                            }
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

    if args.task.is_some() {
        let backend = TestBackend::new(110, 34);
        let mut final_terminal = Terminal::new(backend)?;
        final_terminal.draw(|frame| draw(frame, &mut app))?;
        let buffer = final_terminal.backend().buffer();
        let width = buffer.area.width as usize;
        for row in buffer.content().chunks(width) {
            println!(
                "{}",
                row.iter().map(|cell| cell.symbol()).collect::<String>()
            );
        }
    }
    result?;
    if let Some(err) = task_error {
        return Err(anyhow::anyhow!(err));
    }
    Ok(())
}

fn main() -> Result<()> {
    let args = Args::parse();
    run(args)
}
