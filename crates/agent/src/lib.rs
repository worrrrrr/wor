pub mod coding;
pub mod permission;
pub mod provider;
pub mod repo_map;
pub mod session;
pub mod tui;

use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use wor_client::{ChatClient, ChatMessage, OpenAiClient, OpenAiConfig};
use wor_knowledge::notes::{NoteCommand, NoteStore, parse_command};
use wor_model::classifier::IntentModel;
use wor_model::hybrid::{Knowledge, Plan};
use wor_plugin::ToolRegistry;
use wor_plugin::tools::{AstroTool, CalcTool, CodeTool, FactsTool, NotesTool, ShellTool};

pub const MAX_TOOL_STEPS: usize = 4;
const HISTORY_TURNS: usize = 10;

#[derive(Clone)]
pub struct AgentConfig {
    pub facts: PathBuf,
    pub sentences: PathBuf,
    pub notes: PathBuf,
    pub user: String,
    pub classifier: Option<PathBuf>,
    pub transcript: Option<PathBuf>,
    pub shell_root: Option<PathBuf>,
    pub code_root: Option<PathBuf>,
    pub api: Option<OpenAiConfig>,
    pub client: Option<Arc<dyn ChatClient>>,
}

impl AgentConfig {
    pub fn default_paths() -> Self {
        Self {
            facts: PathBuf::from("crates/model/data/facts.tsv"),
            sentences: PathBuf::from("crates/model/data/sentences.tsv"),
            notes: PathBuf::from("runs/notes.jsonl"),
            user: "local".to_string(),
            classifier: None,
            transcript: Some(PathBuf::from("runs/transcript.jsonl")),
            shell_root: None,
            code_root: None,
            api: None,
            client: None,
        }
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct TranscriptLine {
    ts: u64,
    user: String,
    input: String,
    reply: String,
}

pub struct PersonalAgent {
    router: Knowledge,
    classifier: Option<IntentModel>,
    notes: NoteStore,
    tools: ToolRegistry,
    user: String,
    transcript: Option<PathBuf>,
    client: Option<Arc<dyn ChatClient>>,
    history: Vec<ChatMessage>,
}

impl PersonalAgent {
    pub fn new(config: AgentConfig) -> Result<Self> {
        let router = Knowledge::load(&config.facts, &config.sentences)?;
        let classifier = match &config.classifier {
            Some(path) => Some(IntentModel::load(path)?),
            None => None,
        };
        let notes = NoteStore::open(&config.notes)?;
        let mut tools = ToolRegistry::new();
        tools.register(Box::new(CalcTool));
        tools.register(Box::new(AstroTool));
        tools.register(Box::new(FactsTool::load(&config.facts)?));
        tools.register(Box::new(NotesTool::new(
            config.notes.clone(),
            config.user.clone(),
        )));
        if let Some(root) = &config.shell_root {
            tools.register(Box::new(ShellTool::new(root, 5)?));
        }
        if let Some(root) = &config.code_root {
            tools.register(Box::new(CodeTool::new(root)?));
        }
        let client: Option<Arc<dyn ChatClient>> = match (config.client, config.api) {
            (Some(client), _) => Some(client),
            (None, Some(api)) => Some(Arc::new(OpenAiClient::new(api)?) as Arc<dyn ChatClient>),
            (None, None) => None,
        };
        Ok(Self {
            router,
            classifier,
            notes,
            tools,
            user: config.user,
            transcript: config.transcript,
            client,
            history: Vec::new(),
        })
    }

    pub fn tools(&self) -> Vec<(String, String)> {
        self.tools.list()
    }

    pub fn respond(&mut self, input: &str) -> Result<String> {
        let input = input.trim();
        if input.is_empty() {
            return Ok("พิมพ์อะไรสักหน่อยได้ไหม".to_string());
        }
        let reply = self.dispatch(input)?;
        self.remember_turn(input, &reply);
        self.log(input, &reply);
        Ok(reply)
    }

    fn dispatch(&mut self, input: &str) -> Result<String> {
        if let Some(command) = parse_command(input) {
            return match command {
                NoteCommand::Remember { key, value } => {
                    self.notes.remember(&self.user, &key, &value, "chat")?;
                    Ok(format!("จดแล้ว: {key} = {value}"))
                }
                NoteCommand::Forget { key } => {
                    if self.notes.forget(&self.user, &key) {
                        Ok(format!("ลืมแล้ว: {key}"))
                    } else {
                        Ok(format!("ไม่พบ note key: {key}"))
                    }
                }
                NoteCommand::Recall { query } => {
                    let found = self.notes.search(&self.user, &query);
                    if found.is_empty() {
                        Ok(format!("ไม่พบข้อมูลที่ตรงกับ: {query}"))
                    } else {
                        Ok(found
                            .iter()
                            .map(|n| format!("{} = {}", n.key, n.value))
                            .collect::<Vec<_>>()
                            .join("\n"))
                    }
                }
            };
        }

        if let Some(rest) = input.strip_prefix('/') {
            return self.slash(rest);
        }

        let mut plan = self.router.plan(input);
        if plan == Plan::Unknown {
            if let Some(model) = &self.classifier {
                let (intent, confidence) = model.predict(input);
                if confidence >= 0.4 {
                    let candidate = self.router.plan_with_intent(input, intent);
                    if candidate != Plan::Unknown {
                        plan = candidate;
                    }
                }
            }
        }
        if plan != Plan::Unknown {
            if let Some(answer) = self.router.execute(&plan) {
                return Ok(answer);
            }
        }
        if self.client.is_some() {
            return self.client_turn(input);
        }
        Ok("ไม่ทราบคำตอบ: ลองถามใหม่หรือใช้ /tools เพื่อดูความสามารถ".to_string())
    }

    fn client_turn(&self, input: &str) -> Result<String> {
        let client = self.client.as_ref().expect("checked by caller");
        let mut messages = vec![ChatMessage::system(self.system_prompt(input))];
        messages.extend(self.history.iter().cloned());
        messages.push(ChatMessage::user(input));
        let specs = self.tools.specs();

        for _ in 0..MAX_TOOL_STEPS {
            let response = match client.complete_with_tools(&messages, &specs) {
                Ok(response) => response,
                Err(err) => return Ok(format!("ไม่ทราบคำตอบ (API error: {err})")),
            };

            // Primary path: the provider returns structured `tool_calls`. Every call in the
            // response runs, then its output goes back as a `tool` message for the next turn.
            if !response.tool_calls.is_empty() {
                let calls = response.tool_calls.clone();
                messages.push(ChatMessage::assistant_tools(
                    response.content.clone(),
                    calls.clone(),
                ));
                for call in calls {
                    let args = crate::coding::parse_arguments(&call.arguments);
                    let result = self
                        .tools
                        .call(&call.name, &args)
                        .unwrap_or_else(|err| format!("ERROR: {err}"));
                    messages.push(ChatMessage::tool_result(call.id, result));
                }
                continue;
            }

            // Fallback: providers without native tool support reply with the text protocol
            // `TOOL <name> <args>`. Kept for local models and OpenAI-compatible servers that
            // ignore the `tools` field; `complete_with_tools` falls back to `complete` there.
            if let Some((name, args)) = parse_tool_line(&response.content) {
                let result = self
                    .tools
                    .call(name, args)
                    .unwrap_or_else(|err| format!("ERROR: {err}"));
                messages.push(ChatMessage::assistant(response.content));
                messages.push(ChatMessage::user(format!("TOOL_RESULT: {result}")));
                continue;
            }

            return Ok(response.content.trim().to_string());
        }
        Ok(format!("หยุดหลังจากใช้ tool ครบ {MAX_TOOL_STEPS} ขั้น"))
    }

    fn system_prompt(&self, input: &str) -> String {
        let tools = self
            .tools
            .list()
            .into_iter()
            .map(|(name, desc)| format!("- {name}: {desc}"))
            .collect::<Vec<_>>()
            .join("\n");
        let mut prompt = format!(
            "You are a local personal assistant. Be concise and honest. If you do not know, say so.\n\
             Available tools:\n{tools}\n\
             Prefer native tool calls; they carry structured arguments.\n\
             Fallback only if the provider has no native tool support: reply with exactly one line: TOOL <name> <args>\n\
             Otherwise answer directly. Never invent tool results."
        );
        let context = self.notes.context(&self.user, input, 5);
        if !context.is_empty() {
            prompt.push_str("\n\nPersonal notes relevant to this question:\n");
            for note in context {
                prompt.push_str(&format!("- {} = {}\n", note.key, note.value));
            }
        }
        prompt
    }

    fn slash(&mut self, command: &str) -> Result<String> {
        let (name, rest) = match command.split_once(' ') {
            Some((n, r)) => (n, r.trim()),
            None => (command, ""),
        };
        match name {
            "tools" => Ok(self
                .tools
                .list()
                .into_iter()
                .map(|(name, desc)| format!("/{name} — {desc}"))
                .collect::<Vec<_>>()
                .join("\n")),
            "help" => Ok("คำสั่ง: /tools, /calc <expr>, /astro sun|animal|chart|bazi ..., /facts ..., /notes ..., /shell ..., /code ...\nหรือถามภาษาธรรมชาติได้เลย".to_string()),
            "calc" => self.tools.call("calc", rest),
            "astro" => self.tools.call("astro", rest),
            "facts" => self.tools.call("facts", rest),
            "notes" => self.tools.call("notes", rest),
            "shell" => self.tools.call("shell", rest),
            "code" => self.tools.call("code", rest),
            other => Ok(format!("ไม่รู้จักคำสั่ง /{other}; ลอง /help")),
        }
    }

    fn remember_turn(&mut self, input: &str, reply: &str) {
        self.history.push(ChatMessage::user(input));
        self.history.push(ChatMessage::assistant(reply));
        while self.history.len() > HISTORY_TURNS * 2 {
            self.history.remove(0);
        }
    }

    fn log(&self, input: &str, reply: &str) {
        let Some(path) = &self.transcript else {
            return;
        };
        let line = TranscriptLine {
            ts: SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_secs())
                .unwrap_or_default(),
            user: self.user.clone(),
            input: input.to_string(),
            reply: reply.to_string(),
        };
        let Ok(json) = serde_json::to_string(&line) else {
            return;
        };
        if let Some(parent) = path.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if let Ok(mut file) = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(path)
        {
            let _ = writeln!(file, "{json}");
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

pub fn load_agent(config: AgentConfig) -> Result<PersonalAgent> {
    PersonalAgent::new(config).context("failed to build personal agent")
}
