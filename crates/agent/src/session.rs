use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SessionEvent {
    Task { ts: u64, text: String },
    Tool { ts: u64, name: String, args: String },
    ToolResult { ts: u64, text: String },
    Answer { ts: u64, text: String },
}

#[derive(Debug, Clone)]
pub struct Session {
    path: PathBuf,
}

impl Session {
    pub fn new(path: impl Into<PathBuf>) -> Self {
        Self { path: path.into() }
    }

    pub fn path(&self) -> &Path {
        &self.path
    }

    pub fn append(&self, event: &SessionEvent) -> Result<()> {
        if let Some(parent) = self.path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let json = serde_json::to_string(event)?;
        let mut file = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&self.path)
            .with_context(|| format!("cannot open session {}", self.path.display()))?;
        writeln!(file, "{json}")?;
        Ok(())
    }

    pub fn load(&self) -> Result<Vec<SessionEvent>> {
        if !self.path.exists() {
            return Ok(Vec::new());
        }
        let raw = std::fs::read_to_string(&self.path)
            .with_context(|| format!("cannot read session {}", self.path.display()))?;
        let mut events = Vec::new();
        for (i, line) in raw.lines().enumerate() {
            if line.trim().is_empty() {
                continue;
            }
            let event: SessionEvent = serde_json::from_str(line)
                .with_context(|| format!("{}:{}: invalid session event", self.path.display(), i + 1))?;
            events.push(event);
        }
        Ok(events)
    }

    pub fn history(&self) -> Result<Vec<(String, String)>> {
        let mut pairs = Vec::new();
        let mut current: Option<String> = None;
        for event in self.load()? {
            match event {
                SessionEvent::Task { text, .. } => current = Some(text),
                SessionEvent::Answer { text, .. } => {
                    if let Some(task) = current.take() {
                        pairs.push((task, text));
                    }
                }
                _ => {}
            }
        }
        Ok(pairs)
    }
}
