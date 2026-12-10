use std::collections::HashSet;
use std::path::Path;

use anyhow::Result;

use serde::{Deserialize, Serialize};

use crate::calc;
use crate::synth::{Fact, Sentence, load_facts, load_sentences};

/// The "method" for one question. Training should target this, never the final answer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "tool", rename_all = "snake_case")]
pub enum Plan {
    Calc {
        expression: String,
    },
    Exact {
        expression: String,
    },
    Lookup {
        relation: String,
        query: String,
        reverse: bool,
    },
    Structure {
        subject: String,
        verb: String,
        object: String,
        mode: StructureMode,
    },
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum StructureMode {
    Label,
    Order,
}

impl Plan {
    /// Compact training/eval encoding: no spaces, pipe-delimited.
    pub fn to_compact(&self) -> String {
        match self {
            Plan::Calc { expression } => format!("calc|{expression}"),
            Plan::Exact { expression } => format!("exact|{expression}"),
            Plan::Lookup {
                relation,
                query,
                reverse,
            } => {
                format!(
                    "lookup|{relation}|{query}|{}",
                    if *reverse { "rev" } else { "fwd" }
                )
            }
            Plan::Structure {
                subject,
                verb,
                object,
                mode,
            } => {
                let mode = match mode {
                    StructureMode::Label => "label",
                    StructureMode::Order => "order",
                };
                format!("structure|{mode}|{subject}|{verb}|{object}")
            }
            Plan::Unknown => "unknown".to_string(),
        }
    }

    pub fn parse_compact(s: &str) -> Option<Self> {
        let parts: Vec<&str> = s.trim().split('|').collect();
        match parts.as_slice() {
            ["calc", expression] if !expression.is_empty() => Some(Plan::Calc {
                expression: (*expression).to_string(),
            }),
            ["exact", expression] if !expression.is_empty() => Some(Plan::Exact {
                expression: (*expression).to_string(),
            }),
            ["lookup", relation, query, "rev"] => Some(Plan::Lookup {
                relation: (*relation).to_string(),
                query: (*query).to_string(),
                reverse: true,
            }),
            ["lookup", relation, query, "fwd"] => Some(Plan::Lookup {
                relation: (*relation).to_string(),
                query: (*query).to_string(),
                reverse: false,
            }),
            ["structure", mode, subject, verb, object] => {
                let mode = match *mode {
                    "label" => StructureMode::Label,
                    "order" => StructureMode::Order,
                    _ => return None,
                };
                if subject.is_empty() || verb.is_empty() || object.is_empty() {
                    return None;
                }
                Some(Plan::Structure {
                    subject: (*subject).to_string(),
                    verb: (*verb).to_string(),
                    object: (*object).to_string(),
                    mode,
                })
            }
            ["unknown"] => Some(Plan::Unknown),
            _ => None,
        }
    }

    pub fn intent(&self) -> &'static str {
        match self {
            Plan::Calc { .. } | Plan::Exact { .. } => "calc",
            Plan::Lookup { .. } => "lookup",
            Plan::Structure { .. } => "structure",
            Plan::Unknown => "unknown",
        }
    }
}

/// Deterministic router: arithmetic -> calculator, sentence structure -> lexicon,
/// facts -> table lookup. No weights are involved.
pub struct Knowledge {
    pub facts: Vec<Fact>,
    pub sentences: Vec<Sentence>,
    subjects: Vec<String>,
    verbs: Vec<String>,
    objects: HashSet<String>,
}

impl Knowledge {
    pub fn load(facts_path: &Path, sentences_path: &Path) -> Result<Self> {
        let facts = load_facts(facts_path)?;
        let sentences = load_sentences(sentences_path)?;
        let mut subjects: Vec<String> = sentences.iter().map(|s| s.subject.clone()).collect();
        let mut verbs: Vec<String> = sentences.iter().map(|s| s.verb.clone()).collect();
        subjects.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
        subjects.dedup();
        verbs.sort_by_key(|s| std::cmp::Reverse(s.chars().count()));
        verbs.dedup();
        let objects = sentences.iter().map(|s| s.object.clone()).collect();
        Ok(Self {
            facts,
            sentences,
            subjects,
            verbs,
            objects,
        })
    }

    pub fn answer(&self, question: &str) -> Option<String> {
        self.execute(&self.plan(question))
    }

    /// Decide *how* to answer without answering. This is the training target.
    pub fn plan(&self, question: &str) -> Plan {
        let normalized = normalize_question(question);
        let q = normalized.trim();

        if let Some(plan) = calc_plan(q) {
            return plan;
        }
        if let Some(plan) = self.structure_plan(q) {
            return plan;
        }
        if let Some((relation, query)) = self.reverse_lookup_query(q) {
            return Plan::Lookup {
                relation,
                query,
                reverse: true,
            };
        }
        if let Some((relation, query)) = self.forward_lookup_query(q) {
            return Plan::Lookup {
                relation,
                query,
                reverse: false,
            };
        }
        Plan::Unknown
    }

    /// Retry slot extraction with a predicted intent when plain rules returned Unknown.
    pub fn plan_with_intent(&self, question: &str, intent: &str) -> Plan {
        let normalized = normalize_question(question);
        let expanded = normalize_number_words(normalized.trim());
        let q = expanded.trim();
        match intent {
            "calc" => calc_plan(q).unwrap_or(Plan::Unknown),
            "lookup" => {
                if let Some((relation, query)) = self.reverse_lookup_query(q) {
                    Plan::Lookup {
                        relation,
                        query,
                        reverse: true,
                    }
                } else if let Some((relation, query)) = self.forward_lookup_query(q) {
                    Plan::Lookup {
                        relation,
                        query,
                        reverse: false,
                    }
                } else {
                    Plan::Unknown
                }
            }
            "structure" => self.structure_plan(q).unwrap_or(Plan::Unknown),
            _ => Plan::Unknown,
        }
    }

    fn structure_plan(&self, q: &str) -> Option<Plan> {
        if q.contains("โครงสร้าง") {
            if let Some(pos) = q.rfind("ประโยค") {
                let text = q[pos + "ประโยค".len()..]
                    .trim_start_matches([':', ' '])
                    .trim();
                if let Some((subject, verb, object)) = self.split_svo(text) {
                    return Some(Plan::Structure {
                        subject,
                        verb,
                        object,
                        mode: StructureMode::Label,
                    });
                }
            }
        }

        if q.contains("ประโยค")
            && (q.contains("ประธาน") || q.contains("กริยา") || q.contains("กรรม"))
        {
            if let Some(pos) = q.rfind("ประโยค") {
                let text = q[pos + "ประโยค".len()..]
                    .trim_start_matches([':', ' '])
                    .trim();
                let text = text.split("มี").next().unwrap_or(text).trim();
                if let Some((subject, verb, object)) = self.split_svo(text) {
                    return Some(Plan::Structure {
                        subject,
                        verb,
                        object,
                        mode: StructureMode::Label,
                    });
                }
            }
        }

        if q.contains("เรียง") {
            let marker = if let Some(pos) = q.rfind("ประโยค") {
                Some(pos + "ประโยค".len())
            } else if let Some(pos) = q.rfind("คำ") {
                Some(pos + "คำ".len())
            } else {
                q.rfind("เรียง").map(|pos| pos + "เรียง".len())
            };
            if let Some(pos) = marker {
                let text = q[pos..].trim_start_matches([':', ' ']).trim();
                let parts: Vec<&str> = if text.contains('/') {
                    text.split('/').map(|p| p.trim()).collect()
                } else {
                    text.split_whitespace().collect()
                };
                if parts.len() == 3 {
                    if let Some((subject, verb, object)) = self.classify_parts(&parts) {
                        return Some(Plan::Structure {
                            subject,
                            verb,
                            object,
                            mode: StructureMode::Order,
                        });
                    }
                }
            }
        }
        None
    }

    pub fn execute(&self, plan: &Plan) -> Option<String> {
        match plan {
            Plan::Calc { expression } => calc::eval(expression).ok().map(calc::format_number),
            Plan::Exact { expression } => calc_exact::rational::eval_exact(expression)
                .ok()
                .map(|value| calc_exact::rational::format(&value)),
            Plan::Lookup {
                relation,
                query,
                reverse,
            } => {
                if *reverse {
                    self.facts
                        .iter()
                        .filter(|f| &f.relation == relation && &f.object == query)
                        .map(|f| f.subject.clone())
                        .next()
                } else {
                    self.facts
                        .iter()
                        .find(|f| &f.relation == relation && &f.subject == query)
                        .map(|f| f.object.clone())
                }
            }
            Plan::Structure {
                subject,
                verb,
                object,
                mode,
            } => Some(match mode {
                StructureMode::Label => format!("ประธาน={subject} กริยา={verb} กรรม={object}"),
                StructureMode::Order => format!("{subject}{verb}{object}"),
            }),
            Plan::Unknown => None,
        }
    }

    fn reverse_lookup_query(&self, q: &str) -> Option<(String, String)> {
        let relation = self.detect_relation(q)?;
        if !matches!(relation, "capital" | "currency" | "language") {
            return None;
        }
        let asks_country = q.contains("ประเทศอะไร")
            || q.contains("ประเทศใด")
            || q.contains("ของอะไร")
            || q.contains("ของประเทศอะไร");
        if !asks_country {
            return None;
        }
        self.facts
            .iter()
            .filter(|f| f.relation == relation && q.contains(&f.object))
            .max_by_key(|f| f.object.chars().count())
            .map(|f| (relation.to_string(), f.object.clone()))
    }

    fn forward_lookup_query(&self, q: &str) -> Option<(String, String)> {
        let subject = self
            .facts
            .iter()
            .filter(|f| q.contains(&f.subject))
            .max_by_key(|f| f.subject.chars().count())?
            .subject
            .clone();
        let relation = self.detect_relation(q)?;
        Some((relation.to_string(), subject))
    }

    fn split_svo(&self, text: &str) -> Option<(String, String, String)> {
        for subject in &self.subjects {
            let Some(rest) = text.strip_prefix(subject) else {
                continue;
            };
            for verb in &self.verbs {
                let Some(rest2) = rest.strip_prefix(verb) else {
                    continue;
                };
                if self.objects.contains(rest2) {
                    return Some((subject.clone(), verb.clone(), rest2.to_string()));
                }
            }
        }
        None
    }

    fn classify_parts(&self, parts: &[&str]) -> Option<(String, String, String)> {
        let mut subject = None;
        let mut verb = None;
        let mut object = None;
        for part in parts {
            if subject.is_none() && self.subjects.iter().any(|s| s == part) {
                subject = Some((*part).to_string());
            } else if verb.is_none() && self.verbs.iter().any(|s| s == part) {
                verb = Some((*part).to_string());
            } else if object.is_none() && self.objects.contains(*part) {
                object = Some((*part).to_string());
            } else {
                return None;
            }
        }
        Some((subject?, verb?, object?))
    }

    fn detect_relation(&self, q: &str) -> Option<&'static str> {
        if q.contains("เมืองหลวง") {
            Some("capital")
        } else if q.contains("สกุลเงิน") || q.contains("เงิน") {
            Some("currency")
        } else if q.contains("ภาษา") {
            Some("language")
        } else if q.contains("กี่จังหวัด")
            || q.contains("จำนวนจังหวัด")
            || q.contains("กี่แห่ง")
            || q.contains("จังหวัดทั้งหมด")
        {
            Some("count")
        } else if q.contains("ภาค") {
            Some("region")
        } else if q.contains("เสียง") || q.contains("ร้อง") {
            Some("animal_sound")
        } else if q.contains("สี") {
            Some("color")
        } else {
            None
        }
    }
}

fn first_number(text: &str) -> Option<f64> {
    let start = text
        .char_indices()
        .find(|(_, c)| c.is_ascii_digit())
        .map(|(i, _)| i)?;
    let mut end = start;
    for (i, c) in text[start..].char_indices() {
        if c.is_ascii_digit() || c == '.' {
            end = start + i + c.len_utf8();
        } else {
            break;
        }
    }
    text[start..end].parse().ok()
}

fn thai_arithmetic_expression(question: &str) -> Option<String> {
    for (word, op) in [("บวก", '+'), ("ลบ", '-'), ("คูณ", '*'), ("หาร", '/')]
    {
        if let Some((left, right)) = question.split_once(word) {
            let numbers = all_numbers(question);
            let (a, b) = match (first_number(left), first_number(right)) {
                (Some(a), Some(b)) => (a, b),
                _ if numbers.len() == 2 => (numbers[0], numbers[1]),
                _ => continue,
            };
            if op == '/' && b == 0.0 {
                return None;
            }
            return Some(format!("{a}{op}{b}"));
        }
    }
    None
}

fn calc_plan(q: &str) -> Option<Plan> {
    if let Some(expression) = thai_arithmetic_expression(q) {
        return Some(Plan::Calc { expression });
    }
    if let Some(expression) = calc::find_expression(q) {
        let wants_exact = q.contains("เศษส่วน") || q.contains("exact") || expression.contains('^');
        if wants_exact && calc_exact::rational::eval_exact(expression).is_ok() {
            return Some(Plan::Exact {
                expression: expression.to_string(),
            });
        }
        if calc::eval(expression).is_ok() {
            return Some(Plan::Calc {
                expression: expression.to_string(),
            });
        }
    }
    None
}

/// Thai number words -> digits for simple 0-99 values (compound 11-19 not supported).
fn normalize_number_words(q: &str) -> String {
    const WORDS: [(&str, &str); 21] = [
        ("เก้าสิบ", "90"),
        ("แปดสิบ", "80"),
        ("เจ็ดสิบ", "70"),
        ("หกสิบ", "60"),
        ("ห้าสิบ", "50"),
        ("สี่สิบ", "40"),
        ("สามสิบ", "30"),
        ("ยี่สิบ", "20"),
        ("ศูนย์", "0"),
        ("หนึ่ง", "1"),
        ("สอง", "2"),
        ("สาม", "3"),
        ("สี่", "4"),
        ("ห้า", "5"),
        ("หก", "6"),
        ("เจ็ด", "7"),
        ("แปด", "8"),
        ("เก้า", "9"),
        ("สิบ", "10"),
        ("ร้อย", "100"),
        ("พัน", "1000"),
    ];
    let mut s = q.to_string();
    for (word, digits) in WORDS {
        s = s.replace(word, digits);
    }
    s
}

/// Expand common aliases once so fact subjects and keyword rules match.
fn normalize_question(question: &str) -> String {
    let mut s = question
        .replace("กรุงเทพฯ", "กรุงเทพมหานคร")
        .replace("กทม", "กรุงเทพมหานคร");
    s = s.replace("สุนัข", "หมา");
    for country in [
        "ญี่ปุ่น",
        "ฝรั่งเศส",
        "อังกฤษ",
        "จีน",
        "เกาหลีใต้",
        "เวียดนาม",
        "อินเดีย",
        "ออสเตรเลีย",
    ] {
        if !s.contains(&format!("ประเทศ{country}")) && s.contains(country) {
            s = s.replace(country, &format!("ประเทศ{country}"));
        }
    }
    s
}

fn all_numbers(text: &str) -> Vec<f64> {
    let chars: Vec<char> = text.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit() {
            let start = i;
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let token: String = chars[start..i].iter().collect();
            if let Ok(v) = token.parse::<f64>() {
                out.push(v);
            }
        } else {
            i += 1;
        }
    }
    out
}
