use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// One append-only memory event. A tombstone has `deleted = true`.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Note {
    pub ts: u64,
    pub user: String,
    pub key: String,
    pub value: String,
    pub source: String,
    #[serde(default)]
    pub deleted: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub enum NoteCommand {
    Remember { key: String, value: String },
    Forget { key: String },
    Recall { query: String },
}

pub struct NoteStore {
    path: PathBuf,
    notes: Vec<Note>,
}

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or_default()
}

pub fn normalize_key(key: &str) -> String {
    let mut out = String::new();
    for c in key.trim().to_lowercase().chars() {
        if c.is_alphanumeric() || ('฀'..='๿').contains(&c) || c == '.' || c == '_' || c == '-' {
            out.push(c);
        } else if c.is_whitespace() {
            if !out.ends_with('.') && !out.is_empty() {
                out.push('.');
            }
        }
    }
    out.trim_matches('.').to_string()
}

impl NoteStore {
    pub fn open(path: &Path) -> Result<Self> {
        let mut notes = Vec::new();
        if path.exists() {
            let raw = std::fs::read_to_string(path)
                .with_context(|| format!("cannot read notes {}", path.display()))?;
            for (i, line) in raw.lines().enumerate() {
                if line.trim().is_empty() {
                    continue;
                }
                let note: Note = serde_json::from_str(line)
                    .with_context(|| format!("{}:{}: invalid note JSON", path.display(), i + 1))?;
                notes.push(note);
            }
        }
        Ok(Self {
            path: path.to_path_buf(),
            notes,
        })
    }

    pub fn remember(&mut self, user: &str, key: &str, value: &str, source: &str) -> Result<Note> {
        let key = normalize_key(key);
        if key.is_empty() {
            bail!("note key must not be empty");
        }
        if value.trim().is_empty() {
            bail!("note value must not be empty");
        }
        let note = Note {
            ts: now(),
            user: user.to_string(),
            key,
            value: value.trim().to_string(),
            source: source.to_string(),
            deleted: false,
        };
        self.notes.push(note.clone());
        self.flush()?;
        Ok(note)
    }

    pub fn forget(&mut self, user: &str, key: &str) -> bool {
        let key = normalize_key(key);
        if self.recall(user, &key).is_none() {
            return false;
        }
        self.notes.push(Note {
            ts: now(),
            user: user.to_string(),
            key,
            value: String::new(),
            source: "forget".to_string(),
            deleted: true,
        });
        self.flush().is_ok()
    }

    /// Newest non-deleted value for an exact key.
    pub fn recall(&self, user: &str, key: &str) -> Option<&Note> {
        let key = normalize_key(key);
        self.notes
            .iter()
            .rev()
            .find(|n| n.user == user && n.key == key)
            .filter(|n| !n.deleted)
    }

    /// Newest value per key, filtered by a lowercase substring of key or value.
    pub fn search(&self, user: &str, query: &str) -> Vec<&Note> {
        let query = query.trim().to_lowercase();
        let mut seen = std::collections::HashSet::new();
        let mut out = Vec::new();
        for note in self.notes.iter().rev() {
            if note.user != user || !seen.insert(note.key.clone()) {
                continue;
            }
            if note.deleted {
                continue;
            }
            if query.is_empty()
                || note.key.to_lowercase().contains(&query)
                || note.value.to_lowercase().contains(&query)
            {
                out.push(note);
            }
        }
        out
    }

    pub fn list(&self, user: &str) -> Vec<&Note> {
        self.search(user, "")
    }

    /// Notes most likely relevant to a question: key/value substring overlap first,
    /// then the most recent notes. Capped by `limit`.
    pub fn context(&self, user: &str, question: &str, limit: usize) -> Vec<&Note> {
        let q = question.to_lowercase();
        let mut scored: Vec<(usize, &Note)> = self
            .list(user)
            .into_iter()
            .map(|note| {
                let mut score = 0usize;
                for part in note.key.split('.') {
                    if part.chars().count() > 1 && q.contains(part) {
                        score += 2;
                    }
                }
                if !note.value.is_empty() && q.contains(&note.value.to_lowercase()) {
                    score += 3;
                }
                (score, note)
            })
            .collect();
        scored.sort_by(|a, b| b.0.cmp(&a.0));
        scored
            .into_iter()
            .take(limit)
            .map(|(_, note)| note)
            .collect()
    }

    pub fn all(&self) -> &[Note] {
        &self.notes
    }

    fn flush(&self) -> Result<()> {
        let mut text = String::new();
        for note in &self.notes {
            text.push_str(&serde_json::to_string(note)?);
            text.push('\n');
        }
        wor_core::atomic_write(&self.path, text.as_bytes())
    }
}

pub fn parse_command(question: &str) -> Option<NoteCommand> {
    let q = question.trim();

    for prefix in ["จำไว้ว่า", "จำไว้:", "จำว่า", "จดว่า", "จด:"]
    {
        if let Some(rest) = q.strip_prefix(prefix) {
            let rest = rest.trim();
            if let Some((key, value)) = rest.split_once('=') {
                let key = normalize_key(key);
                let value = value.trim().to_string();
                if !key.is_empty() && !value.is_empty() {
                    return Some(NoteCommand::Remember { key, value });
                }
            }
            return None;
        }
    }

    for prefix in ["ลืม:", "ลืม ", "ลบ:", "ลบ "] {
        if let Some(rest) = q.strip_prefix(prefix) {
            let key = normalize_key(rest);
            if !key.is_empty() {
                return Some(NoteCommand::Forget { key });
            }
            return None;
        }
    }

    for prefix in ["จำอะไรเกี่ยวกับ", "ทวน:", "ทวน ", "ค้น:", "ค้น "]
    {
        if let Some(rest) = q.strip_prefix(prefix) {
            let query = rest.trim().to_string();
            if !query.is_empty() {
                return Some(NoteCommand::Recall { query });
            }
            return None;
        }
    }

    None
}
