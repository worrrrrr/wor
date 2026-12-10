use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use wor_knowledge::notes::{NoteCommand, NoteStore, parse_command};
use wor_model::classifier::IntentModel;
use wor_model::hybrid::{Knowledge, Plan};

/// Answer one question with deterministic rules + facts + calculator (no model).
#[derive(Parser, Debug)]
#[command(
    name = "ask",
    version,
    about = "Rule-based answer: facts, calculator, sentence structure"
)]
struct Args {
    /// Question text
    #[arg(long)]
    question: String,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    /// Print the typed plan (the "method") without executing it
    #[arg(long)]
    plan: bool,
    /// Optional intent classifier used only when rules return Unknown
    #[arg(long)]
    classifier: Option<PathBuf>,
    /// JSONL personal notebook
    #[arg(long, default_value = "runs/notes.jsonl")]
    notes: PathBuf,
    /// Notebook namespace
    #[arg(long, default_value = "local")]
    user: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let mut notes = NoteStore::open(&args.notes)?;
    if let Some(command) = parse_command(&args.question) {
        match command {
            NoteCommand::Remember { key, value } => {
                notes.remember(&args.user, &key, &value, "chat")?;
                println!("จดแล้ว: {key} = {value}");
            }
            NoteCommand::Forget { key } => {
                if notes.forget(&args.user, &key) {
                    println!("ลืมแล้ว: {key}");
                } else {
                    println!("ไม่พบ note key: {key}");
                }
            }
            NoteCommand::Recall { query } => {
                let found = notes.search(&args.user, &query);
                if found.is_empty() {
                    println!("ไม่พบข้อมูลที่ตรงกับ: {query}");
                } else {
                    for note in found {
                        println!("{} = {}", note.key, note.value);
                    }
                }
            }
        }
        return Ok(());
    }

    let knowledge = Knowledge::load(&args.facts, &args.sentences)?;
    let classifier = match &args.classifier {
        Some(path) => Some(IntentModel::load(path)?),
        None => None,
    };

    let mut plan = knowledge.plan(&args.question);
    if plan == Plan::Unknown {
        if let Some(model) = &classifier {
            let (intent, confidence) = model.predict(&args.question);
            if confidence >= 0.4 {
                let candidate = knowledge.plan_with_intent(&args.question, intent);
                if candidate != Plan::Unknown {
                    plan = candidate;
                }
            }
        }
    }

    if args.plan {
        println!("{}", serde_json::to_string_pretty(&plan)?);
        return Ok(());
    }
    match knowledge.execute(&plan) {
        Some(answer) => println!("{answer}"),
        None => {
            println!("ไม่ทราบคำตอบ: ไม่มี rule ที่ตรงกับคำถามนี้");
        }
    }
    Ok(())
}
