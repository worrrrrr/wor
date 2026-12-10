use std::path::Path;

use anyhow::{Context, Result, bail};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

use crate::calc;
use crate::eval::EvalItem;

#[derive(Debug, Clone, PartialEq)]
pub struct Fact {
    pub subject: String,
    pub relation: String,
    pub object: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Sentence {
    pub subject: String,
    pub verb: String,
    pub object: String,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Pair {
    pub question: String,
    pub answer: String,
}

/// Three training phrasings plus one held-out eval phrasing for each relation.
fn templates(relation: &str) -> Option<[&'static str; 4]> {
    Some(match relation {
        "region" => [
            "จังหวัด{s}อยู่ในภาคใด",
            "ภาคของจังหวัด{s}คืออะไร",
            "จังหวัด{s}ตั้งอยู่ในภาคใด",
            "จังหวัด{s}อยู่ภาคอะไร",
        ],
        "capital" => [
            "เมืองหลวงของ{s}คืออะไร",
            "เมืองหลวงของ{s}ชื่ออะไร",
            "{s}มีเมืองหลวงชื่ออะไร",
            "เมืองหลวงของ{s}คือเมืองใด",
        ],
        "currency" => [
            "สกุลเงินของ{s}คืออะไร",
            "{s}ใช้สกุลเงินอะไร",
            "สกุลเงินของ{s}ชื่ออะไร",
            "{s}ใช้เงินสกุลใด",
        ],
        "language" => [
            "{s}พูดภาษาอะไร",
            "ภาษาของ{s}คืออะไร",
            "{s}ใช้ภาษาอะไร",
            "ภาษาประจำ{s}คือภาษาใด",
        ],
        "count" => [
            "{s}มีกี่จังหวัด",
            "จำนวนจังหวัดของ{s}คือเท่าไร",
            "{s}มีจำนวนจังหวัดเท่าไร",
            "{s}มีทั้งหมดกี่จังหวัด",
        ],
        "animal_sound" => [
            "เสียงร้องของ{s}คืออะไร",
            "{s}ร้องว่าอะไร",
            "เสียงของ{s}เป็นอย่างไร",
            "{s}มีเสียงร้องว่าอย่างไร",
        ],
        "color" => [
            "{s}มีสีอะไร",
            "สีของ{s}คือสีอะไร",
            "{s}เป็นสีอะไร",
            "สีของ{s}เป็นสีใด",
        ],
        _ => return None,
    })
}

pub fn load_facts(path: &Path) -> Result<Vec<Fact>> {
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
                "{}:{}: expected 3 tab-separated columns (subject, relation, object), got {}",
                path.display(),
                i + 1,
                cols.len()
            );
        }
        let fact = Fact {
            subject: cols[0].trim().to_string(),
            relation: cols[1].trim().to_string(),
            object: cols[2].trim().to_string(),
        };
        if fact.subject.is_empty() || fact.object.is_empty() {
            bail!(
                "{}:{}: subject and object must not be empty",
                path.display(),
                i + 1
            );
        }
        if templates(&fact.relation).is_none() {
            bail!(
                "{}:{}: unknown relation '{}'",
                path.display(),
                i + 1,
                fact.relation
            );
        }
        facts.push(fact);
    }
    if facts.is_empty() {
        bail!("no facts found in {}", path.display());
    }
    Ok(facts)
}

pub fn load_sentences(path: &Path) -> Result<Vec<Sentence>> {
    let raw = std::fs::read_to_string(path)
        .with_context(|| format!("cannot read sentences {}", path.display()))?;
    let mut out = Vec::new();
    for (i, line) in raw.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let cols: Vec<&str> = line.split('\t').collect();
        if cols.len() != 3 {
            bail!(
                "{}:{}: expected 3 tab-separated columns (subject, verb, object), got {}",
                path.display(),
                i + 1,
                cols.len()
            );
        }
        out.push(Sentence {
            subject: cols[0].trim().to_string(),
            verb: cols[1].trim().to_string(),
            object: cols[2].trim().to_string(),
        });
    }
    if out.is_empty() {
        bail!("no sentences found in {}", path.display());
    }
    Ok(out)
}

pub fn sentence_pairs(s: &Sentence) -> Vec<Pair> {
    vec![
        Pair {
            question: format!(
                "เรียงคำให้เป็นประโยค: {} / {} / {}",
                s.object, s.verb, s.subject
            ),
            answer: format!("{}{}{}", s.subject, s.verb, s.object),
        },
        Pair {
            question: format!("โครงสร้างประโยค: {}{}{}", s.subject, s.verb, s.object),
            answer: format!("ประธาน={} กริยา={} กรรม={}", s.subject, s.verb, s.object),
        },
    ]
}

pub fn arithmetic_pairs(n: usize, lo: i64, hi: i64, seed: u64) -> Vec<Pair> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| {
            let a = rng.gen_range(lo..=hi);
            let b = rng.gen_range(lo..=hi);
            Pair {
                question: format!("{a} บวก {b} เท่ากับเท่าไร"),
                answer: (a + b).to_string(),
            }
        })
        .collect()
}

/// Decimal arithmetic where the answer is a tool call, not a memorized number.
pub fn tool_pairs(n: usize, seed: u64) -> Vec<Pair> {
    let mut rng = StdRng::seed_from_u64(seed ^ 0x7f4a_3c21);
    (0..n)
        .map(|_| {
            let mut a = rng.gen_range(-990i64..=990) as f64 / 10.0;
            let mut b = rng.gen_range(-990i64..=990) as f64 / 10.0;
            let op = ["+", "-", "*", "/"][rng.gen_range(0..4)];
            if op == "/" && b == 0.0 {
                b = 1.0;
            }
            if a == 0.0 {
                a = 0.5;
            }
            let a_s = calc::format_number(a);
            let b_s = calc::format_number(b);
            Pair {
                question: format!("ใช้เครื่องคิดเลข: {a_s} {op} {b_s}"),
                answer: format!("[[calc:{a_s}{op}{b_s}]]"),
            }
        })
        .collect()
}

pub fn fact_questions(fact: &Fact) -> Vec<String> {
    let t = templates(&fact.relation).expect("validated at load time");
    t.iter()
        .map(|template| template.replace("{s}", &fact.subject))
        .collect()
}

pub fn train_pairs(facts: &[Fact], sentences: &[Sentence], seed: u64) -> Vec<Pair> {
    let mut pairs = Vec::new();
    for fact in facts {
        let t = templates(&fact.relation).expect("validated at load time");
        for template in &t[..3] {
            pairs.push(Pair {
                question: template.replace("{s}", &fact.subject),
                answer: fact.object.clone(),
            });
        }
    }
    for sentence in sentences {
        pairs.extend(sentence_pairs(sentence));
    }
    pairs.extend(arithmetic_pairs(20_000, 0, 20, seed));
    pairs.extend(tool_pairs(5_000, seed));
    pairs
}

pub fn eval_items(facts: &[Fact], sentences: &[Sentence], seed: u64) -> Vec<EvalItem> {
    let mut items = Vec::new();
    for fact in facts {
        let t = templates(&fact.relation).expect("validated at load time");
        items.push(EvalItem {
            question: t[3].replace("{s}", &fact.subject),
            answers: vec![fact.object.clone()],
            exact: false,
            category: "facts".into(),
        });
    }
    let n = sentences.len();
    for (i, sentence) in sentences.iter().enumerate() {
        let composed = Sentence {
            subject: sentence.subject.clone(),
            verb: sentences[(i + 3) % n].verb.clone(),
            object: sentences[(i + 7) % n].object.clone(),
        };
        for pair in sentence_pairs(&composed) {
            items.push(EvalItem {
                question: pair.question,
                answers: vec![pair.answer],
                exact: true,
                category: "structure".into(),
            });
        }
    }
    for pair in tool_pairs(40, seed ^ 0x51f1_0a7e) {
        let expr = calc::find_call(&pair.answer).expect("tool pair contains a call");
        let value = calc::eval(expr).expect("tool pair expression is valid");
        items.push(EvalItem {
            question: pair.question,
            answers: vec![calc::format_number(value)],
            exact: true,
            category: "tool".into(),
        });
    }
    for pair in arithmetic_pairs(40, 21, 99, seed ^ 0x9e37_79b9) {
        items.push(EvalItem {
            question: pair.question,
            answers: vec![pair.answer],
            exact: true,
            category: "arithmetic".into(),
        });
    }
    items
}

pub fn to_text(pairs: &[Pair]) -> String {
    let mut out = String::new();
    for pair in pairs {
        out.push_str("ถาม: ");
        out.push_str(&pair.question);
        out.push_str("\nตอบ: ");
        out.push_str(&pair.answer);
        out.push_str("\n\n");
    }
    out
}
