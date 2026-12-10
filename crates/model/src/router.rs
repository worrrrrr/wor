use std::collections::HashSet;

use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

use crate::hybrid::{Knowledge, Plan};
use crate::synth::{arithmetic_pairs, fact_questions, sentence_pairs, tool_pairs};

/// One teacher-labelled example: question -> method.
#[derive(Clone, Debug, PartialEq)]
pub struct Sample {
    pub question: String,
    pub plan: Plan,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RouterItem {
    pub question: String,
    pub plan: String,
}

const PREFIXES: [&str; 5] = [
    "ช่วยบอกว่า",
    "อยากรู้ว่า",
    "ถามหน่อยว่า",
    "รบกวนบอกว่า",
    "บอกหน่อยว่า",
];

const SUFFIXES: [&str; 5] = ["ครับ", "คะ", "หน่อย", "ได้ไหม", "จ้า"];

const SYNONYMS: [(&str, &str); 11] = [
    ("อยู่ภาคใด", "อยู่ภาคไหน"),
    ("โครงสร้างประโยค", "โครงสร้างของประโยค"),
    ("เรียงคำให้เป็นประโยค", "เรียงประโยค"),
    ("เท่ากับเท่าไร", "ได้เท่าไร"),
    ("เสียงร้องของ", "เสียงของ"),
    ("สกุลเงินของ", "เงินของ"),
    ("เมืองหลวงของ", "เมืองหลวง"),
    ("พูดภาษาอะไร", "ใช้ภาษาอะไร"),
    ("มีสีอะไร", "เป็นสีอะไร"),
    ("คืออะไร", "คืออะไร"),
    ("มีกี่จังหวัด", "มีกี่จังหวัด"),
];

const ALIASES: [(&str, &str); 6] = [
    ("กรุงเทพมหานคร", "กรุงเทพฯ"),
    ("ประเทศญี่ปุ่น", "ญี่ปุ่น"),
    ("ประเทศจีน", "จีน"),
    ("ประเทศฝรั่งเศส", "ฝรั่งเศส"),
    ("ประเทศอังกฤษ", "อังกฤษ"),
    ("หมา", "สุนัข"),
];

fn unknown_train() -> Vec<&'static str> {
    vec![
        "วันนี้อากาศเป็นอย่างไร",
        "ช่วยเล่าเรื่องตลกให้ฟัง",
        "ใครเป็นประธานาธิบดีสหรัฐ",
        "อาหารเย็นควรกินอะไร",
        "ช่วยแนะนำหนังน่าดู",
        "พรุ่งนี้ฝนจะตกไหม",
        "ควรออกกำลังกายกี่นาที",
        "ช่วยเขียนกลอนสั้นๆ",
        "ราคาทองวันนี้เท่าไร",
        "ช่วยแปลคำนี้เป็นอังกฤษ",
    ]
}

fn unknown_eval() -> Vec<&'static str> {
    vec![
        "วันนี้ฝนจะตกไหม",
        "ช่วยแต่งกลอนให้หน่อย",
        "ใครชนะบอลเมื่อคืน",
        "อาหารเช้าควรกินอะไร",
        "ช่วยแปลประโยคนี้เป็นอังกฤษ",
        "อากาศพรุ่งนี้เป็นอย่างไร",
        "ช่วยเล่าเรื่องผีให้ฟัง",
        "ควรลงทุนหุ้นอะไร",
        "ช่วยเขียนอีเมลลาป่วย",
        "วันเกิดคุณคือวันไหน",
    ]
}

fn base_samples(knowledge: &Knowledge, seed: u64) -> Vec<Sample> {
    let mut out = Vec::new();
    let mut seen = HashSet::new();
    let push = |question: String, out: &mut Vec<Sample>, seen: &mut HashSet<String>| {
        if !seen.insert(question.clone()) {
            return;
        }
        let plan = knowledge.plan(&question);
        if plan != Plan::Unknown {
            out.push(Sample { question, plan });
        }
    };

    for fact in &knowledge.facts {
        for question in fact_questions(fact) {
            push(question, &mut out, &mut seen);
        }
    }
    for sentence in &knowledge.sentences {
        for pair in sentence_pairs(sentence) {
            push(pair.question, &mut out, &mut seen);
        }
    }
    for pair in arithmetic_pairs(2000, 0, 20, seed) {
        push(pair.question, &mut out, &mut seen);
    }
    for pair in tool_pairs(2000, seed ^ 0x5a5a) {
        push(pair.question, &mut out, &mut seen);
    }
    out
}

fn synonym(question: &str) -> Option<String> {
    for (from, to) in SYNONYMS {
        if from != to && question.contains(from) {
            return Some(question.replacen(from, to, 1));
        }
    }
    None
}

fn alias(question: &str) -> Option<String> {
    for (from, to) in ALIASES {
        if question.contains(from) {
            return Some(question.replacen(from, to, 1));
        }
    }
    None
}

/// style 1 = polite prefix, style 2 = polite suffix, style 3 = synonym, style 4 = alias.
fn augment(question: &str, style: u8, variant: usize) -> Option<String> {
    match style {
        1 => Some(format!(
            "{}{}",
            PREFIXES[variant % PREFIXES.len()],
            question
        )),
        2 => Some(format!(
            "{}{}",
            question,
            SUFFIXES[variant % SUFFIXES.len()]
        )),
        3 => synonym(question),
        4 => alias(question),
        _ => None,
    }
}

fn consistent(knowledge: &Knowledge, base: &Sample, question: String) -> Option<Sample> {
    let plan = knowledge.plan(&question);
    if plan == base.plan {
        Some(Sample { question, plan })
    } else {
        None
    }
}

pub fn build(knowledge: &Knowledge, seed: u64) -> (Vec<Sample>, Vec<Sample>) {
    let base = base_samples(knowledge, seed);

    let mut train = base.clone();
    for sample in &base {
        for style in [1u8, 2u8] {
            for variant in 0..2 {
                if let Some(question) = augment(&sample.question, style, variant) {
                    if let Some(added) = consistent(knowledge, sample, question) {
                        train.push(added);
                    }
                }
            }
        }
    }
    for question in unknown_train() {
        train.push(Sample {
            question: question.to_string(),
            plan: Plan::Unknown,
        });
    }

    let mut seen_train = HashSet::new();
    train.retain(|s| seen_train.insert(s.question.clone()));
    let train_questions: HashSet<String> = train.iter().map(|s| s.question.clone()).collect();

    let mut eval = Vec::new();
    let mut seen_eval = HashSet::new();
    for sample in &base {
        for style in [3u8, 4u8] {
            if let Some(question) = augment(&sample.question, style, 0) {
                if let Some(added) = consistent(knowledge, sample, question) {
                    if !train_questions.contains(&added.question)
                        && seen_eval.insert(added.question.clone())
                    {
                        eval.push(added);
                    }
                }
            }
        }
    }
    for question in unknown_eval() {
        eval.push(Sample {
            question: question.to_string(),
            plan: Plan::Unknown,
        });
    }

    let mut rng = StdRng::seed_from_u64(seed);
    eval.shuffle(&mut rng);
    let mut by_intent: Vec<Sample> = Vec::new();
    for intent in ["calc", "lookup", "structure", "unknown"] {
        let cap = if intent == "unknown" { 10 } else { 100 };
        let mut picked = 0;
        for sample in eval.iter().filter(|s| s.plan.intent() == intent) {
            if picked >= cap {
                break;
            }
            if !by_intent.iter().any(|s| s.question == sample.question) {
                by_intent.push(sample.clone());
                picked += 1;
            }
        }
    }
    (train, by_intent)
}

pub fn to_text(samples: &[Sample]) -> String {
    let mut out = String::new();
    for sample in samples {
        out.push_str("ถาม: ");
        out.push_str(&sample.question);
        out.push_str("\nแผน: ");
        out.push_str(&sample.plan.to_compact());
        out.push_str("\n\n");
    }
    out
}

pub fn to_router_items(samples: &[Sample]) -> Vec<RouterItem> {
    samples
        .iter()
        .map(|s| RouterItem {
            question: s.question.clone(),
            plan: s.plan.to_compact(),
        })
        .collect()
}
