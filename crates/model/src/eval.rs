use std::collections::BTreeMap;
use std::path::Path;

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

use crate::model::TinyGpt;
use crate::sample::{Sampling, generate};
use crate::tokenizer::Vocab;

fn default_category() -> String {
    "general".to_string()
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct EvalItem {
    pub question: String,
    pub answers: Vec<String>,
    #[serde(default)]
    pub exact: bool,
    #[serde(default = "default_category")]
    pub category: String,
}

#[derive(Debug, Clone, Default)]
pub struct CategoryScore {
    pub total: usize,
    pub correct: usize,
}

impl CategoryScore {
    pub fn accuracy(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.correct as f64 / self.total as f64
        }
    }
}

#[derive(Debug, Clone)]
pub struct Failure {
    pub question: String,
    pub expected: Vec<String>,
    pub generated: String,
}

#[derive(Debug, Clone, Default)]
pub struct Report {
    pub total: usize,
    pub correct: usize,
    pub failures: Vec<Failure>,
    pub by_category: BTreeMap<String, CategoryScore>,
}

impl Report {
    pub fn accuracy(&self) -> f64 {
        if self.total == 0 {
            0.0
        } else {
            self.correct as f64 / self.total as f64
        }
    }

    /// Score one generation and update the overall and per-category tallies.
    pub fn record(&mut self, item: &EvalItem, generated: &str) -> bool {
        let ok = matches_generation(item, generated);
        self.total += 1;
        if ok {
            self.correct += 1;
        }
        let entry = self.by_category.entry(item.category.clone()).or_default();
        entry.total += 1;
        if ok {
            entry.correct += 1;
        }
        if !ok {
            self.failures.push(Failure {
                question: item.question.clone(),
                expected: item.answers.clone(),
                generated: extract_answer(generated).to_string(),
            });
        }
        ok
    }
}

pub fn load_items(path: &Path) -> Result<Vec<EvalItem>> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read eval file {}", path.display()))?;
    let mut items = Vec::new();
    for (i, line) in raw.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let item: EvalItem = serde_json::from_str(line)
            .with_context(|| format!("{}:{}: invalid eval JSON", path.display(), i + 1))?;
        if item.answers.is_empty() {
            anyhow::bail!("{}:{}: eval item has no answers", path.display(), i + 1);
        }
        items.push(item);
    }
    if items.is_empty() {
        anyhow::bail!("no eval items in {}", path.display());
    }
    Ok(items)
}

pub fn normalize(s: &str) -> String {
    s.replace("<unk>", "")
        .chars()
        .filter(|c| c.is_ascii_alphanumeric() || ('\u{0E00}'..='\u{0E7F}').contains(c))
        .flat_map(|c| c.to_lowercase())
        .collect()
}

/// Take the first generated line, dropping an echoed "ตอบ:" label.
pub fn extract_answer(generated: &str) -> &str {
    let s = generated.trim_start();
    let first = s.lines().next().unwrap_or("");
    let first = first.split("ตอบ:").last().unwrap_or(first);
    first.split("ถาม:").next().unwrap_or(first).trim()
}

pub fn matches_generation(item: &EvalItem, generated: &str) -> bool {
    if let Some(Ok(value)) = crate::calc::resolve(generated) {
        if item
            .answers
            .iter()
            .any(|answer| crate::calc::numbers_equal(answer, &value))
        {
            return true;
        }
    }
    let got = normalize(extract_answer(generated));
    if got.is_empty() {
        return false;
    }
    item.answers.iter().any(|answer| {
        let want = normalize(answer);
        if want.is_empty() {
            return false;
        }
        if item.exact {
            got == want
        } else {
            got.contains(&want)
        }
    })
}

pub fn run(
    model: &TinyGpt,
    vocab: &Vocab,
    items: &[EvalItem],
    max_new: usize,
    sampling: &Sampling,
) -> Result<Report> {
    let mut report = Report::default();
    for item in items {
        let prompt = format!("ถาม: {}\nตอบ: ", item.question);
        let (ids, _unknown) = vocab.encode(&prompt);
        let out = generate(model, &ids, max_new, sampling)?;
        let continuation = vocab.decode(&out[ids.len()..]);
        report.record(item, &continuation);
    }
    Ok(report)
}
