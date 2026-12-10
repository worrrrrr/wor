use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::mpsc::Sender;

use anyhow::{Result, bail};
use wor_client::{ChatClient, ChatMessage};
use wor_plugin::ToolRegistry;
use wor_plugin::coding::register_coding_tools;
use wor_plugin::mcp::{McpConfig, connect_all, register_mcp_tools};

use crate::permission::{Approver, PermissionMode, is_write_tool};
use crate::repo_map::{RepoMap, compact_tool_output};
use crate::session::{Session, SessionEvent, now};

#[derive(Debug, Clone)]
pub enum CodingEvent {
    Delta(String),
    ToolCall { name: String, args: String },
    ToolResult { text: String },
}

pub struct CodingAgent {
    client: Arc<dyn ChatClient>,
    tools: ToolRegistry,
    root: PathBuf,
    permission: PermissionMode,
    approver: Option<Arc<dyn Approver>>,
    max_steps: usize,
    history: Vec<ChatMessage>,
    session: Option<Session>,
    reporter: Option<Sender<CodingEvent>>,
    repo_map: RepoMap,
    context_budget: usize,
    streaming: bool,
}

#[derive(Debug, Clone)]
pub struct TaskResult {
    pub answer: String,
    pub trace: Vec<String>,
}

impl CodingAgent {
    pub fn new(
        root: PathBuf,
        client: Arc<dyn ChatClient>,
        permission: PermissionMode,
        approver: Option<Arc<dyn Approver>>,
        max_steps: usize,
    ) -> Result<Self> {
        let root = root.canonicalize()?;
        let mut tools = ToolRegistry::new();
        register_coding_tools(&mut tools, &root)?;
        let repo_map = RepoMap::build(&root, 3000, 512 * 1024)?;
        Ok(Self {
            client,
            tools,
            root,
            permission,
            approver,
            max_steps: max_steps.max(1),
            history: Vec::new(),
            session: None,
            reporter: None,
            repo_map,
            context_budget: 4000,
            streaming: false,
        })
    }

    pub fn with_session(mut self, session: Session) -> Self {
        self.session = Some(session);
        self
    }

    pub fn with_reporter(mut self, reporter: Sender<CodingEvent>) -> Self {
        self.reporter = Some(reporter);
        self
    }

    pub fn with_mcp_config(mut self, path: &Path) -> Result<Self> {
        let config = McpConfig::load(path)?;
        let clients = connect_all(&config)?;
        register_mcp_tools(&mut self.tools, clients)?;
        Ok(self)
    }

    pub fn with_streaming(mut self, streaming: bool) -> Self {
        self.streaming = streaming;
        self
    }

    pub fn with_context_budget(mut self, budget: usize) -> Self {
        self.context_budget = budget.max(200);
        self
    }

    pub fn context_preview(&self, task: &str) -> String {
        self.repo_map.context_for(task, self.context_budget)
    }

    pub fn resume(&mut self) -> Result<usize> {
        let Some(session) = &self.session else {
            return Ok(0);
        };
        let pairs = session.history()?;
        for (task, answer) in &pairs {
            self.history.push(ChatMessage::user(task.clone()));
            self.history.push(ChatMessage::assistant(answer.clone()));
        }
        while self.history.len() > 20 {
            self.history.remove(0);
        }
        Ok(pairs.len())
    }

    pub fn history_len(&self) -> usize {
        self.history.len()
    }

    pub fn tools(&self) -> Vec<(String, String)> {
        self.tools.list()
    }

    pub fn run_task(&mut self, task: &str) -> Result<TaskResult> {
        self.log(SessionEvent::Task { ts: now(), text: task.to_string() });
        let mut messages = vec![ChatMessage::system(self.system_prompt(task))];
        messages.extend(self.history.iter().cloned());
        messages.push(ChatMessage::user(task));
        let specs = self.tools.specs();
        let native = self.client.supports_native_tools();
        let mut trace = Vec::new();

        for _ in 0..self.max_steps {
            if native {
                let response = if self.streaming && self.client.supports_streaming() {
                    let reporter = self.reporter.clone();
                    self.client.stream(&messages, &specs, &mut |text| {
                        if let Some(reporter) = &reporter {
                            let _ = reporter.send(CodingEvent::Delta(text.to_string()));
                        }
                    })?
                } else {
                    self.client.complete_with_tools(&messages, &specs)?
                };
                if response.tool_calls.is_empty() {
                    let answer = if response.content.trim().is_empty() {
                        "done".to_string()
                    } else {
                        response.content.trim().to_string()
                    };
                    self.finish(task, &answer);
                    return Ok(TaskResult { answer, trace });
                }
                let content = response.content.clone();
                messages.push(ChatMessage::assistant_tools(content, response.tool_calls.clone()));
                for call in &response.tool_calls {
                    let args = if call.name.starts_with("mcp_") {
                        call.arguments.clone()
                    } else {
                        parse_arguments(&call.arguments)
                    };
                    trace.push(format!("→ {} {}", call.name, one_line(&args)));
                    self.log(SessionEvent::Tool { ts: now(), name: call.name.clone(), args: args.clone() });
                    self.emit(CodingEvent::ToolCall { name: call.name.clone(), args: args.clone() });
                    let text = match self.call_tool(&call.name, &args) {
                        Ok(text) => text,
                        Err(err) => format!("ERROR: {err}"),
                    };
                    let text = compact_tool_output(&text, 8000);
                    trace.push(format!("← {}", one_line(&text)));
                    self.log(SessionEvent::ToolResult { ts: now(), text: text.clone() });
                    self.emit(CodingEvent::ToolResult { text: text.clone() });
                    messages.push(ChatMessage::tool_result(call.id.clone(), text));
                }
            } else {
                let response = self.client.complete(&messages)?;
                if let Some((name, raw_args)) = parse_tool_line(&response) {
                    let args = if name.starts_with("mcp_") {
                        raw_args.to_string()
                    } else {
                        parse_arguments(raw_args)
                    };
                    trace.push(format!("→ {name} {}", one_line(&args)));
                    self.log(SessionEvent::Tool { ts: now(), name: name.to_string(), args: args.to_string() });
                    self.emit(CodingEvent::ToolCall { name: name.to_string(), args: args.to_string() });
                    let text = match self.call_tool(name, &args) {
                        Ok(text) => text,
                        Err(err) => format!("ERROR: {err}"),
                    };
                    let text = compact_tool_output(&text, 8000);
                    trace.push(format!("← {}", one_line(&text)));
                    self.log(SessionEvent::ToolResult { ts: now(), text: text.clone() });
                    self.emit(CodingEvent::ToolResult { text: text.clone() });
                    messages.push(ChatMessage::assistant(response));
                    messages.push(ChatMessage::user(format!("TOOL_RESULT: {text}")));
                } else {
                    let answer = response.trim().to_string();
                    self.finish(task, &answer);
                    return Ok(TaskResult { answer, trace });
                }
            }
        }

        let answer = format!("stopped after {} steps", self.max_steps);
        self.finish(task, &answer);
        Ok(TaskResult { answer, trace })
    }

    fn call_tool(&self, name: &str, args: &str) -> Result<String> {
        if is_write_tool(name) {
            match self.permission {
                PermissionMode::ReadOnly => bail!("permission denied: read-only mode"),
                PermissionMode::Ask => {
                    let approved = self
                        .approver
                        .as_ref()
                        .map(|approver| approver.approve(name, args))
                        .unwrap_or(false);
                    if !approved {
                        bail!("permission denied: not approved");
                    }
                }
                PermissionMode::Allow => {}
            }
        }
        self.tools.call(name, args)
    }

    fn system_prompt(&self, task: &str) -> String {
        let tools = self
            .tools
            .list()
            .into_iter()
            .map(|(name, desc)| format!("- {name}: {desc}"))
            .collect::<Vec<_>>()
            .join("\n");
        format!(
            "You are wor-harness, a coding agent working in {}.\n\
             Work like a senior engineer: inspect before editing, make minimal patches, run tests,\n\
             and report what changed and what passed. Never invent tool output.\n\
             Permission mode: {:?}.\n\
             Available tools:\n{tools}\n\
             The shell is cmd.exe on Windows: use type/dir/del/findstr or python, not cat/ls/rm.\n\
             Commands already run with the workspace root as the working directory: use relative\n\
             paths, never `cd` and never `/C:` paths. Example: `python test_calc.py`.\n\
             If the provider supports native tool calls, use them. Otherwise reply with exactly one line:\n\
             TOOL <name> <args>\n\
             When the task is complete, answer with a short summary.\n\
             Repository map (bounded; use read_file for full contents):\n{}",
            self.root.display(),
            self.permission,
            self.repo_map.context_for(task, self.context_budget)
        )
    }

    fn log(&self, event: SessionEvent) {
        if let Some(session) = &self.session {
            let _ = session.append(&event);
        }
    }

    fn emit(&self, event: CodingEvent) {
        if let Some(reporter) = &self.reporter {
            let _ = reporter.send(event);
        }
    }

    fn finish(&mut self, task: &str, answer: &str) {
        self.log(SessionEvent::Answer { ts: now(), text: answer.to_string() });
        self.remember(task, answer);
    }

    fn remember(&mut self, task: &str, answer: &str) {
        self.history.push(ChatMessage::user(task));
        self.history.push(ChatMessage::assistant(answer));
        while self.history.len() > 20 {
            self.history.remove(0);
        }
    }
}

pub fn parse_tool_line(text: &str) -> Option<(&str, &str)> {
    let line = text.trim().lines().next()?.trim();
    let rest = line.strip_prefix("TOOL ")?;
    let (name, args) = rest.split_once(' ').unwrap_or((rest, ""));
    let name = name.trim();
    if name.is_empty() {
        return None;
    }
    Some((name, args.trim()))
}

fn unquote(value: &str) -> String {
    let value = value.trim();
    if value.len() >= 2 && value.starts_with('"') && value.ends_with('"') {
        if let Ok(unquoted) = serde_json::from_str::<String>(value) {
            return unquoted;
        }
    }
    value.to_string()
}

/// Normalize the many shapes models use for tool arguments into the string form
/// expected by the built-in coding tools. MCP tools bypass this and receive raw JSON.
pub fn parse_arguments(raw: &str) -> String {
    let Ok(value) = serde_json::from_str::<serde_json::Value>(raw) else {
        return raw.to_string();
    };
    if let Some(args) = value.get("args").and_then(|v| v.as_str()) {
        return unquote(args);
    }
    if let Some(object) = value.as_object() {
        let path = object.get("path").and_then(|v| v.as_str());
        let old = object.get("old").and_then(|v| v.as_str());
        let new = object.get("new").and_then(|v| v.as_str());
        if let (Some(path), Some(old), Some(new)) = (path, old, new) {
            return format!("{path}\n{old}\n---\n{new}");
        }
        let content = object.get("content").and_then(|v| v.as_str());
        if let (Some(path), Some(content)) = (path, content) {
            return format!("{path}\n{content}");
        }
        if let Some(command) = object.get("command") {
            if let Some(text) = command.as_str() {
                return unquote(text);
            }
            if let Some(items) = command.as_array() {
                return items
                    .iter()
                    .filter_map(|v| v.as_str())
                    .collect::<Vec<_>>()
                    .join(" ");
            }
        }
        for key in ["path", "file", "pattern", "query", "input", "text", "expression"] {
            if let Some(text) = object.get(key).and_then(|v| v.as_str()) {
                return unquote(text);
            }
        }
        if let Some(text) = object.values().find_map(|v| v.as_str()) {
            return unquote(text);
        }
        if let Some(items) = object
            .values()
            .find_map(|v| v.as_array())
            .filter(|items| items.iter().all(|v| v.is_string()))
        {
            return items
                .iter()
                .filter_map(|v| v.as_str())
                .collect::<Vec<_>>()
                .join(" ");
        }
    }
    if let Some(items) = value.as_array() {
        return items
            .iter()
            .filter_map(|v| v.as_str())
            .collect::<Vec<_>>()
            .join(" ");
    }
    value.as_str().map(unquote).unwrap_or_else(|| raw.to_string())
}

fn one_line(text: &str) -> String {
    let text = text.replace('\n', "\\n");
    if text.chars().count() > 160 {
        let truncated: String = text.chars().take(160).collect();
        format!("{truncated}…")
    } else {
        text
    }
}
