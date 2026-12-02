//! Terminal runtime: terminal setup, key handling, and background runs.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Duration;

use crossterm::event::{self, Event, KeyCode, KeyEventKind};
use ratatui::DefaultTerminal;
use wor_app::{Workbench, create_provider};
use wor_models::AppEvent;

use super::state::{AppState, Focus, InputMode, RunRequest};

/// Open the shared database and run the interactive workbench.
pub fn run() -> Result<(), Box<dyn std::error::Error>> {
    let database_path = std::env::var("WOR_DB_PATH").unwrap_or_else(|_| "wor.sqlite3".into());
    let workbench = Arc::new(Workbench::open(database_path)?);
    let state = AppState::new(Arc::clone(&workbench))?;

    let mut terminal = ratatui::init();
    let result = event_loop(&mut terminal, state, workbench);
    ratatui::restore();
    result
}

enum KeyAction {
    None,
    Quit,
    Run(RunRequest),
}

fn event_loop(
    terminal: &mut DefaultTerminal,
    mut state: AppState,
    workbench: Arc<Workbench>,
) -> Result<(), Box<dyn std::error::Error>> {
    let events: Receiver<AppEvent> = workbench.subscribe();
    let (results, finished) = channel::<Result<(), String>>();
    let cancel = Arc::new(AtomicBool::new(false));

    loop {
        terminal.draw(|frame| super::ui::draw(frame, &state))?;

        while event::poll(Duration::from_millis(50))? {
            let Event::Key(key) = event::read()? else {
                continue;
            };
            if key.kind != KeyEventKind::Press {
                continue;
            }
            if state.running && key.code == KeyCode::Esc {
                cancel.store(true, Ordering::Relaxed);
                state.status = "Cancelling…".into();
                continue;
            }
            match handle_key(&mut state, key.code) {
                KeyAction::Quit => return Ok(()),
                KeyAction::Run(request) => start_run(&mut state, &results, &cancel, request),
                KeyAction::None => {}
            }
        }

        while let Ok(event) = events.try_recv() {
            if let AppEvent::AssistantDelta {
                conversation_id,
                delta,
            } = event
            {
                state.apply_delta(conversation_id, &delta);
            }
        }

        while let Ok(result) = finished.try_recv() {
            state.finish_run(result.err());
        }
    }
}

fn handle_key(state: &mut AppState, code: KeyCode) -> KeyAction {
    if state.input_mode != InputMode::None {
        match code {
            KeyCode::Esc => state.cancel_input(),
            KeyCode::Enter => {
                if let Some(request) = state.submit_input() {
                    return KeyAction::Run(request);
                }
            }
            KeyCode::Backspace => state.pop_char(),
            KeyCode::Char(character) => state.push_char(character),
            _ => {}
        }
        return KeyAction::None;
    }

    match code {
        KeyCode::Char('q') => return KeyAction::Quit,
        KeyCode::Tab => state.cycle_focus(),
        KeyCode::Up => state.move_up(),
        KeyCode::Down => state.move_down(),
        KeyCode::Enter => match state.focus {
            Focus::Agents => state.select_agent(state.agent_index),
            Focus::Conversations => state.select_conversation(state.conversation_index),
            Focus::Input => {}
        },
        KeyCode::Char('a') => state.begin_input(InputMode::NewAgent),
        KeyCode::Char('c') => state.begin_input(InputMode::NewConversation),
        KeyCode::Char('i') => state.begin_input(InputMode::Message),
        KeyCode::Char('p') => state.toggle_provider(),
        _ => {}
    }
    KeyAction::None
}

fn start_run(
    state: &mut AppState,
    results: &Sender<Result<(), String>>,
    cancel: &Arc<AtomicBool>,
    request: RunRequest,
) {
    let provider = match create_provider(&state.settings) {
        Ok(provider) => provider,
        Err(error) => {
            state.running = false;
            state.status = error.to_string();
            return;
        }
    };
    cancel.store(false, Ordering::Relaxed);
    state.running = true;
    state.status = "Waiting for the model… (Esc cancels)".into();

    let workbench = Arc::clone(&state.workbench);
    let results = results.clone();
    let cancel = Arc::clone(cancel);
    std::thread::spawn(move || {
        let outcome = workbench
            .run_agent_cancellable(
                request.agent_id,
                request.conversation_id,
                provider.as_ref(),
                &cancel,
            )
            .map(|_| ())
            .map_err(|error| error.to_string());
        let _ = results.send(outcome);
    });
}
