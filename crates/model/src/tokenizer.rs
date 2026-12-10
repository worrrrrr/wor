use std::collections::{BTreeSet, HashMap};
use std::path::Path;

use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

pub const UNK_ID: u32 = 0;
pub const UNK_TOKEN: &str = "<unk>";

#[derive(Serialize, Deserialize)]
struct VocabFile {
    alphabet: String,
}

/// Character-level vocabulary. Id 0 is reserved for unknown characters.
#[derive(Debug, Clone)]
pub struct Vocab {
    chars: Vec<char>,
    index: HashMap<char, u32>,
}

impl Vocab {
    pub fn build(text: &str) -> Self {
        let set: BTreeSet<char> = text
            .chars()
            .filter(|c| !c.is_control() || matches!(c, '\n' | '\t'))
            .collect();
        Self::from_chars(set.into_iter().collect())
    }

    pub fn from_chars(chars: Vec<char>) -> Self {
        let index = chars
            .iter()
            .enumerate()
            .map(|(i, &c)| (c, i as u32 + 1))
            .collect();
        Self { chars, index }
    }

    pub fn chars(&self) -> &[char] {
        &self.chars
    }

    pub fn vocab_size(&self) -> usize {
        self.chars.len() + 1
    }

    /// Encode text, returning the ids and the number of unknown characters.
    pub fn encode(&self, text: &str) -> (Vec<u32>, usize) {
        let mut ids = Vec::with_capacity(text.len());
        let mut unknown = 0usize;
        for c in text.chars() {
            match self.index.get(&c) {
                Some(&id) => ids.push(id),
                None => {
                    ids.push(UNK_ID);
                    unknown += 1;
                }
            }
        }
        (ids, unknown)
    }

    pub fn decode(&self, ids: &[u32]) -> String {
        let mut out = String::with_capacity(ids.len());
        for &id in ids {
            if id == UNK_ID {
                out.push_str(UNK_TOKEN);
            } else if let Some(c) = self.chars.get((id - 1) as usize) {
                out.push(*c);
            } else {
                out.push_str(UNK_TOKEN);
            }
        }
        out
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let alphabet: String = self.chars.iter().collect();
        let json = serde_json::to_vec_pretty(&VocabFile { alphabet })?;
        crate::io_util::atomic_write(path, &json)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read(path)?;
        let file: VocabFile = serde_json::from_slice(&raw)?;
        let chars: Vec<char> = file.alphabet.chars().collect();
        if chars.is_empty() {
            bail!("vocabulary file is empty: {}", path.display());
        }
        Ok(Self::from_chars(chars))
    }
}
