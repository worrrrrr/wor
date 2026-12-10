#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::collections::HashMap;
use std::io::Write;
use std::path::PathBuf;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, mpsc};
use std::thread;

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, Manager, State, WebviewUrl, WebviewWindowBuilder};
use wor_agent::coding::{CodingAgent, CodingEvent};
use wor_agent::permission::{Approver, PermissionMode};
use wor_agent::provider::{ProviderOptions, build as build_provider};

fn write_log(payload: &serde_json::Value) {
    if let Ok(path) = std::env::var("WOR_DESKTOP_EVENT_LOG") {
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{payload}");
        }
    }
}

fn emit(app: &AppHandle, payload: serde_json::Value) {
    write_log(&payload);
    let _ = app.emit("agent-event", payload.clone());
    if payload.get("type").and_then(|value| value.as_str()) == Some("done")
        && std::env::var("WOR_DESKTOP_EXIT_ON_DONE").ok().as_deref() == Some("1")
    {
        app.exit(0);
    }
}

struct Approvals {
    pending: Mutex<HashMap<u64, mpsc::Sender<bool>>>,
    next: AtomicU64,
}

impl Approvals {
    fn new() -> Self {
        Self { pending: Mutex::new(HashMap::new()), next: AtomicU64::new(1) }
    }
}

struct TauriApprover {
    app: AppHandle,
    approvals: Arc<Approvals>,
}

impl Approver for TauriApprover {
    fn approve(&self, tool: &str, args: &str) -> bool {
        let id = self.approvals.next.fetch_add(1, Ordering::SeqCst);
        let (tx, rx) = mpsc::channel();
        self.approvals.pending.lock().unwrap().insert(id, tx);
        emit(
            &self.app,
            serde_json::json!({"type": "approval", "id": id, "tool": tool, "args": args}),
        );
        rx.recv().unwrap_or(false)
    }
}

#[derive(Debug, Deserialize)]
struct RunRequest {
    root: String,
    provider: String,
    model: Option<String>,
    task: String,
    mode: Option<String>,
}

#[derive(Debug, Serialize)]
struct Bootstrap {
    root: String,
    provider: String,
    model: String,
    task: String,
    mode: String,
    autorun: bool,
}

#[tauri::command]
fn bootstrap() -> Bootstrap {
    let env_or = |key: &str, default: &str| {
        std::env::var(key).unwrap_or_else(|_| default.to_string())
    };
    Bootstrap {
        root: env_or("WOR_DESKTOP_ROOT", "."),
        provider: env_or("WOR_DESKTOP_PROVIDER", "ollama"),
        model: env_or("WOR_DESKTOP_MODEL", "lfm3:1.7b"),
        task: env_or("WOR_DESKTOP_TASK", ""),
        mode: env_or("WOR_DESKTOP_MODE", "ask"),
        autorun: std::env::var("WOR_DESKTOP_AUTORUN").ok().as_deref() == Some("1"),
    }
}

#[tauri::command]
fn resolve_approval(approvals: State<'_, Arc<Approvals>>, id: u64, allow: bool) {
    if let Some(tx) = approvals.pending.lock().unwrap().remove(&id) {
        let _ = tx.send(allow);
    }
}

#[tauri::command]
fn run_task(
    app: AppHandle,
    approvals: State<'_, Arc<Approvals>>,
    req: RunRequest,
) -> Result<(), String> {
    if req.task.trim().is_empty() {
        return Err("task is empty".to_string());
    }
    let approvals = approvals.inner().clone();
    let app_for_worker = app.clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mode = req
            .mode
            .as_deref()
            .and_then(PermissionMode::parse)
            .unwrap_or(PermissionMode::Ask);
        let provider = match build_provider(&ProviderOptions {
            provider: req.provider,
            model: req.model,
            base_url: None,
            api_key: None,
        }) {
            Ok(provider) => provider,
            Err(err) => {
                emit(
                    &app_for_worker,
                    serde_json::json!({"type": "error", "text": err.to_string()}),
                );
                return;
            }
        };

        let approver: Option<Arc<dyn Approver>> = if mode == PermissionMode::Ask {
            Some(Arc::new(TauriApprover {
                app: app_for_worker.clone(),
                approvals: approvals.clone(),
            }))
        } else {
            None
        };

        let (tx, rx) = mpsc::channel::<CodingEvent>();
        let app_forward = app_for_worker.clone();
        thread::spawn(move || {
            while let Ok(event) = rx.recv() {
                let payload = match event {
                    CodingEvent::Delta(text) => serde_json::json!({"type": "delta", "text": text}),
                    CodingEvent::ToolCall { name, args } => {
                        serde_json::json!({"type": "tool", "kind": "call", "name": name, "text": args})
                    }
                    CodingEvent::ToolResult { text } => {
                        serde_json::json!({"type": "tool", "kind": "result", "text": text})
                    }
                };
                emit(&app_forward, payload);
            }
        });

        let mut agent = match CodingAgent::new(
            PathBuf::from(&req.root),
            provider.client,
            mode,
            approver,
            24,
        ) {
            Ok(agent) => agent.with_reporter(tx).with_streaming(true),
            Err(err) => {
                emit(
                    &app_for_worker,
                    serde_json::json!({"type": "error", "text": err.to_string()}),
                );
                return;
            }
        };

        match agent.run_task(&req.task) {
            Ok(result) => {
                emit(
                    &app_for_worker,
                    serde_json::json!({"type": "answer", "text": result.answer}),
                );
            }
            Err(err) => {
                emit(
                    &app_for_worker,
                    serde_json::json!({"type": "error", "text": err.to_string()}),
                );
            }
        }
        emit(&app_for_worker, serde_json::json!({"type": "done"}));
    });
    Ok(())
}

fn headless_main() {
    let root = std::env::var("WOR_DESKTOP_ROOT").unwrap_or_else(|_| ".".to_string());
    let provider_name = std::env::var("WOR_DESKTOP_PROVIDER").unwrap_or_else(|_| "ollama".to_string());
    let model = std::env::var("WOR_DESKTOP_MODEL").ok();
    let task = std::env::var("WOR_DESKTOP_TASK").unwrap_or_default();
    if task.trim().is_empty() {
        eprintln!("WOR_DESKTOP_TASK is empty");
        std::process::exit(2);
    }
    let provider = match build_provider(&ProviderOptions {
        provider: provider_name,
        model,
        base_url: None,
        api_key: None,
    }) {
        Ok(provider) => provider,
        Err(err) => {
            write_log(&serde_json::json!({"type": "error", "text": err.to_string()}));
            eprintln!("provider error: {err}");
            std::process::exit(1);
        }
    };
    let (tx, rx) = mpsc::channel::<CodingEvent>();
    thread::spawn(move || {
        while let Ok(event) = rx.recv() {
            let payload = match event {
                CodingEvent::Delta(text) => serde_json::json!({"type": "delta", "text": text}),
                CodingEvent::ToolCall { name, args } => {
                    serde_json::json!({"type": "tool", "kind": "call", "name": name, "text": args})
                }
                CodingEvent::ToolResult { text } => {
                    serde_json::json!({"type": "tool", "kind": "result", "text": text})
                }
            };
            write_log(&payload);
        }
    });
    let mut agent = match CodingAgent::new(
        PathBuf::from(root),
        provider.client,
        PermissionMode::Allow,
        None,
        24,
    ) {
        Ok(agent) => agent.with_reporter(tx).with_streaming(true),
        Err(err) => {
            write_log(&serde_json::json!({"type": "error", "text": err.to_string()}));
            eprintln!("agent error: {err}");
            std::process::exit(1);
        }
    };
    match agent.run_task(&task) {
        Ok(result) => {
            write_log(&serde_json::json!({"type": "answer", "text": result.answer}));
            write_log(&serde_json::json!({"type": "done"}));
        }
        Err(err) => {
            write_log(&serde_json::json!({"type": "error", "text": err.to_string()}));
            std::process::exit(1);
        }
    }
}

fn main() {
    if std::env::var("WOR_DESKTOP_HEADLESS").ok().as_deref() == Some("1") {
        headless_main();
        return;
    }
    tauri::Builder::default()
        .manage(Arc::new(Approvals::new()))
        .setup(|app| {
            // WebView2 needs a user data folder its browser process can write to. Locked-down
            // Windows profiles (restricted tokens, sandbox ACLs) can reject the per-user app data
            // path, so try an explicit override, the app data dir, and portable locations in turn.
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Some(dir) = std::env::var_os("WOR_DESKTOP_WEBVIEW_DATA") {
                candidates.push(PathBuf::from(dir));
            }
            if let Ok(dir) = app.path().app_local_data_dir() {
                candidates.push(dir.join("EBWebView"));
            }
            if let Some(profile) = std::env::var_os("USERPROFILE") {
                candidates.push(PathBuf::from(profile).join(".wor-harness").join("EBWebView"));
            }
            if let Ok(exe) = std::env::current_exe() {
                if let Some(dir) = exe.parent() {
                    candidates.push(dir.join(".wor-webview2"));
                }
            }
            if let Ok(dir) = std::env::current_dir() {
                candidates.push(dir.join(".wor-webview2"));
            }
            candidates.dedup();

            let mut errors = Vec::new();
            for (index, data_dir) in candidates.into_iter().enumerate() {
                if let Err(err) = std::fs::create_dir_all(&data_dir) {
                    errors.push(format!("{}: {err}", data_dir.display()));
                    continue;
                }
                let label = if index == 0 { "main".to_string() } else { format!("main-{index}") };
                let built = WebviewWindowBuilder::new(app, label, WebviewUrl::App("index.html".into()))
                    .title("wor-harness")
                    .inner_size(1100.0, 800.0)
                    .resizable(true)
                    .data_directory(data_dir.clone())
                    .build();
                match built {
                    Ok(window) => {
                        if std::env::var("WOR_DESKTOP_HIDDEN").ok().as_deref() == Some("1") {
                            let _ = window.hide();
                        }
                        return Ok(());
                    }
                    Err(err) => errors.push(format!("{}: {err}", data_dir.display())),
                }
            }
            Err(errors.join(" | ").into())
        })
        .invoke_handler(tauri::generate_handler![run_task, resolve_approval, bootstrap])
        .run(tauri::generate_context!())
        .expect("error while running wor-harness desktop");
}
