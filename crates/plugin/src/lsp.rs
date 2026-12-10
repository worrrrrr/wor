use std::io::{BufRead, BufReader, Write};
use std::path::Path;
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError};
use std::thread;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use serde_json::{Value, json};
use url::Url;
use wor_core::Tool;

#[derive(Debug, Clone)]
pub struct LspConfig {
    pub command: String,
    pub args: Vec<String>,
    pub language_id: String,
}

impl LspConfig {
    pub fn detect(path: &Path) -> Result<Self> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_lowercase();
        let config = match ext.as_str() {
            "rs" => Self {
                command: "rust-analyzer".into(),
                args: vec![],
                language_id: "rust".into(),
            },
            "py" => Self {
                command: "pyright-langserver".into(),
                args: vec!["--stdio".into()],
                language_id: "python".into(),
            },
            "ts" | "tsx" | "js" | "jsx" => Self {
                command: "typescript-language-server".into(),
                args: vec!["--stdio".into()],
                language_id: "typescript".into(),
            },
            "go" => Self {
                command: "gopls".into(),
                args: vec![],
                language_id: "go".into(),
            },
            "c" | "h" | "cpp" | "hpp" => Self {
                command: "clangd".into(),
                args: vec![],
                language_id: "cpp".into(),
            },
            other => bail!("no LSP server configured for extension '{other}'"),
        };
        Ok(config)
    }

    pub fn fake_python(script: &Path) -> Self {
        Self {
            command: "python".into(),
            args: vec![script.display().to_string()],
            language_id: "rust".into(),
        }
    }
}

#[derive(Debug, Clone)]
pub struct Diagnostic {
    pub line: u32,
    pub character: u32,
    pub severity: &'static str,
    pub message: String,
    pub source: String,
}

fn read_message<R: BufRead>(reader: &mut R) -> Result<Option<Value>> {
    let mut content_length: Option<usize> = None;
    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let trimmed = line.trim_end_matches(['\r', '\n']);
        if trimmed.is_empty() {
            break;
        }
        if let Some(rest) = trimmed.strip_prefix("Content-Length:") {
            content_length = Some(rest.trim().parse().context("invalid Content-Length")?);
        }
    }
    let length = content_length.ok_or_else(|| anyhow::anyhow!("missing Content-Length"))?;
    let mut body = vec![0u8; length];
    reader.read_exact(&mut body)?;
    Ok(Some(serde_json::from_slice(&body)?))
}

fn write_message<W: Write>(writer: &mut W, value: &Value) -> Result<()> {
    let body = serde_json::to_vec(value)?;
    write!(writer, "Content-Length: {}\r\n\r\n", body.len())?;
    writer.write_all(&body)?;
    writer.flush()?;
    Ok(())
}

fn parse_diagnostics(params: &Value) -> Vec<Diagnostic> {
    params
        .get("diagnostics")
        .and_then(|v| v.as_array())
        .map(|items| {
            items
                .iter()
                .map(|item| {
                    let line = item.pointer("/range/start/line").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
                    let character = item
                        .pointer("/range/start/character")
                        .and_then(|v| v.as_u64())
                        .unwrap_or(0) as u32;
                    let severity = match item.get("severity").and_then(|v| v.as_u64()).unwrap_or(3) {
                        1 => "error",
                        2 => "warning",
                        4 => "hint",
                        _ => "info",
                    };
                    let message = item.get("message").and_then(|v| v.as_str()).unwrap_or("").to_string();
                    let source = item.get("source").and_then(|v| v.as_str()).unwrap_or("lsp").to_string();
                    Diagnostic { line, character, severity, message, source }
                })
                .collect()
        })
        .unwrap_or_default()
}

struct Client {
    child: Child,
    stdin: ChildStdin,
    rx: Receiver<Value>,
    next_id: i64,
    debug: bool,
}

impl Client {
    fn start(config: &LspConfig) -> Result<Self> {
        let debug = std::env::var("WOR_LSP_DEBUG").is_ok();
        let mut child = Command::new(&config.command)
            .args(&config.args)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(if debug { Stdio::inherit() } else { Stdio::null() })
            .spawn()
            .with_context(|| format!("cannot start LSP server '{}'", config.command))?;
        let stdin = child.stdin.take().expect("stdin");
        let stdout = child.stdout.take().expect("stdout");
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || {
            let mut reader = BufReader::new(stdout);
            while let Ok(Some(value)) = read_message(&mut reader) {
                if tx.send(value).is_err() {
                    break;
                }
            }
        });
        Ok(Self { child, stdin, rx, next_id: 1, debug })
    }

    fn send(&mut self, value: &Value) -> Result<()> {
        if self.debug {
            eprintln!("LSP >> {value}");
        }
        write_message(&mut self.stdin, value)
    }

    fn handle_server_message(&mut self, message: &Value) -> Result<()> {
        let Some(method) = message.get("method").and_then(|v| v.as_str()) else {
            return Ok(());
        };
        let Some(id) = message.get("id") else {
            return Ok(());
        };
        let result = match method {
            "workspace/configuration" => json!([null]),
            "workspace/workspaceFolders" => json!([]),
            _ => Value::Null,
        };
        self.send(&json!({"jsonrpc": "2.0", "id": id, "result": result}))
    }

    fn request(&mut self, method: &str, params: Value, timeout: Duration) -> Result<Value> {
        let id = self.next_id;
        self.next_id += 1;
        self.send(&json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}))?;
        let deadline = Instant::now() + timeout;
        loop {
            let remaining = deadline.saturating_duration_since(Instant::now());
            if remaining.is_zero() {
                bail!("LSP request '{method}' timed out");
            }
            let message = self
                .rx
                .recv_timeout(remaining)
                .with_context(|| format!("LSP server exited during '{method}'"))?;
            if message.get("method").is_none()
                && message.get("id").and_then(|v| v.as_i64()) == Some(id)
            {
                if let Some(error) = message.get("error") {
                    bail!("LSP error: {error}");
                }
                return Ok(message.get("result").cloned().unwrap_or(Value::Null));
            }
            self.handle_server_message(&message)?;
        }
    }

    fn notify(&mut self, method: &str, params: Value) -> Result<()> {
        self.send(&json!({"jsonrpc": "2.0", "method": method, "params": params}))
    }

    fn wait_diagnostics(
        &mut self,
        expected: &Path,
        timeout: Duration,
        settle: Duration,
    ) -> Result<Vec<Diagnostic>> {
        let normalize = |path: &Path| {
            path.to_string_lossy()
                .trim_start_matches(r"\\?\")
                .replace('\\', "/")
                .to_lowercase()
        };
        let expected = normalize(expected);
        let deadline = Instant::now() + timeout;
        let mut latest: Option<Vec<Diagnostic>> = None;
        let mut settle_at: Option<Instant> = None;
        loop {
            let now = Instant::now();
            if now >= deadline {
                break;
            }
            let wait = if let Some(at) = settle_at {
                at.saturating_duration_since(now).min(deadline.saturating_duration_since(now))
            } else {
                deadline.saturating_duration_since(now)
            };
            if wait.is_zero() {
                break;
            }
            match self.rx.recv_timeout(wait) {
                Ok(message) => {
                    if self.debug {
                        eprintln!("LSP << {message}");
                    }
                    if let Some(method) = message.get("method").and_then(|v| v.as_str()) {
                        if method == "textDocument/publishDiagnostics" {
                            let params = message.get("params").cloned().unwrap_or(Value::Null);
                            let matches = params
                                .get("uri")
                                .and_then(|v| v.as_str())
                                .and_then(|uri| Url::parse(uri).ok())
                                .and_then(|url| url.to_file_path().ok())
                                .map(|path| normalize(&path) == expected)
                                .unwrap_or(false);
                            if matches {
                                latest = Some(parse_diagnostics(&params));
                                settle_at = Some(Instant::now() + settle);
                            }
                        } else {
                            self.handle_server_message(&message)?;
                        }
                    } else {
                        self.handle_server_message(&message)?;
                    }
                }
                Err(RecvTimeoutError::Timeout) => {
                    if latest.is_some() {
                        break;
                    }
                }
                Err(RecvTimeoutError::Disconnected) => break,
            }
        }
        Ok(latest.unwrap_or_default())
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

/// Start a language server, open the file and return its diagnostics.
pub fn diagnose(
    root: &Path,
    file: &Path,
    config: &LspConfig,
    timeout: Duration,
    settle: Duration,
) -> Result<Vec<Diagnostic>> {
    let root = root.canonicalize().context("workspace root does not exist")?;
    let file = file.canonicalize().with_context(|| format!("file does not exist: {}", file.display()))?;
    let root_uri = Url::from_directory_path(&root)
        .map_err(|_| anyhow::anyhow!("cannot build file URI for {}", root.display()))?;
    let file_uri = Url::from_file_path(&file)
        .map_err(|_| anyhow::anyhow!("cannot build file URI for {}", file.display()))?;
    let text = std::fs::read_to_string(&file)?;

    let mut client = Client::start(config)?;
    client.request(
        "initialize",
        json!({
            "processId": null,
            "clientInfo": {"name": "wor-harness", "version": "0.1"},
            "rootUri": root_uri.as_str(),
            "capabilities": {},
            "workspaceFolders": [{"uri": root_uri.as_str(), "name": "workspace"}]
        }),
        timeout,
    )?;
    client.notify("initialized", json!({}))?;
    client.notify(
        "textDocument/didOpen",
        json!({
            "textDocument": {
                "uri": file_uri.as_str(),
                "languageId": config.language_id,
                "version": 1,
                "text": text
            }
        }),
    )?;
    client.wait_diagnostics(&file, timeout, settle)
}

pub struct LspDiagnosticsTool {
    root: std::path::PathBuf,
    config: Option<LspConfig>,
    timeout: Duration,
    settle: Duration,
}

impl LspDiagnosticsTool {
    pub fn new(root: &Path) -> Result<Self> {
        Ok(Self {
            root: root.canonicalize()?,
            config: None,
            timeout: Duration::from_secs(60),
            settle: Duration::from_millis(3000),
        })
    }

    pub fn with_config(root: &Path, config: LspConfig) -> Result<Self> {
        Ok(Self {
            root: root.canonicalize()?,
            config: Some(config),
            timeout: Duration::from_secs(10),
            settle: Duration::from_millis(150),
        })
    }
}

impl Tool for LspDiagnosticsTool {
    fn name(&self) -> &str {
        "lsp_diagnostics"
    }

    fn description(&self) -> &str {
        "lsp_diagnostics <path> — start the language server and return diagnostics"
    }

    fn call(&self, args: &str) -> Result<String> {
        let relative = args.trim();
        if relative.is_empty() {
            bail!("lsp_diagnostics needs a file path");
        }
        let file = wor_sandbox::resolve_path(&self.root, relative)?;
        let config = match &self.config {
            Some(config) => config.clone(),
            None => LspConfig::detect(&file)?,
        };
        let diagnostics = diagnose(&self.root, &file, &config, self.timeout, self.settle)?;
        if diagnostics.is_empty() {
            return Ok(format!("no diagnostics for {relative}"));
        }
        Ok(diagnostics
            .iter()
            .map(|d| {
                format!(
                    "{}:{}:{} {}: {} [{}]",
                    relative,
                    d.line + 1,
                    d.character + 1,
                    d.severity,
                    d.message,
                    d.source
                )
            })
            .collect::<Vec<_>>()
            .join("\n"))
    }
}
