use std::path::Path;

use anyhow::{Context, Result, bail};

#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    pub subject: String,
    pub relation: String,
    pub object: String,
}

pub struct FactStore {
    facts: Vec<Fact>,
}

impl FactStore {
    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read_to_string(path)
            .with_context(|| format!("cannot read facts {}", path.display()))?;
        let mut facts = Vec::new();
        for (i, line) in raw.lines().enumerate() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let cols: Vec<&str> = line.split('\t').collect();
            if cols.len() != 3 {
                bail!(
                    "{}:{}: expected subject, relation, object",
                    path.display(),
                    i + 1
                );
            }
            facts.push(Fact {
                subject: cols[0].trim().to_string(),
                relation: cols[1].trim().to_string(),
                object: cols[2].trim().to_string(),
            });
        }
        if facts.is_empty() {
            bail!("no facts in {}", path.display());
        }
        Ok(Self { facts })
    }

    pub fn all(&self) -> &[Fact] {
        &self.facts
    }

    pub fn value(&self, relation: &str, query: &str, reverse: bool) -> Option<&str> {
        self.facts
            .iter()
            .find(|f| {
                f.relation == relation
                    && if reverse {
                        f.object == query
                    } else {
                        f.subject == query
                    }
            })
            .map(|f| {
                if reverse {
                    f.subject.as_str()
                } else {
                    f.object.as_str()
                }
            })
    }

    /// Longest subject contained in the question.
    pub fn longest_subject(&self, question: &str) -> Option<&Fact> {
        self.facts
            .iter()
            .filter(|f| question.contains(&f.subject))
            .max_by_key(|f| f.subject.chars().count())
    }
}
