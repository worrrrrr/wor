use std::path::PathBuf;

use anyhow::Result;
use clap::Parser;

use wor_model::classifier::IntentModel;
use wor_model::eval::{Report, load_items};
use wor_model::hybrid::{Knowledge, Plan};

/// Score the deterministic hybrid router on the same eval file as the model.
#[derive(Parser, Debug)]
#[command(
    name = "eval_hybrid",
    version,
    about = "Per-category accuracy for rules + facts + calc"
)]
struct Args {
    #[arg(long, default_value = "crates/model/data/eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value_t = 10)]
    failures: usize,
    /// Optional intent classifier used only when rules return Unknown
    #[arg(long)]
    classifier: Option<PathBuf>,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let knowledge = Knowledge::load(&args.facts, &args.sentences)?;
    let classifier = match &args.classifier {
        Some(path) => Some(IntentModel::load(path)?),
        None => None,
    };
    let items = load_items(&args.eval)?;
    let mut report = Report::default();
    let mut fallbacks = 0usize;
    let mut fallback_rescued = 0usize;
    for item in &items {
        let mut plan = knowledge.plan(&item.question);
        if plan == Plan::Unknown {
            if let Some(model) = &classifier {
                let (intent, confidence) = model.predict(&item.question);
                if confidence >= 0.4 {
                    fallbacks += 1;
                    let candidate = knowledge.plan_with_intent(&item.question, intent);
                    if candidate != Plan::Unknown {
                        plan = candidate;
                        fallback_rescued += 1;
                    }
                }
            }
        }
        let generated = knowledge.execute(&plan).unwrap_or_default();
        report.record(item, &generated);
    }
    println!("fallbacks {fallbacks}, rescued {fallback_rescued}");

    println!(
        "hybrid accuracy {}/{} ({:.1}%)",
        report.correct,
        report.total,
        report.accuracy() * 100.0
    );
    for (name, score) in &report.by_category {
        println!(
            "  {name:<12} {}/{} ({:.1}%)",
            score.correct,
            score.total,
            score.accuracy() * 100.0
        );
    }
    for failure in report.failures.iter().take(args.failures) {
        println!(
            "MISS q={:?} want={:?} got={:?}",
            failure.question, failure.expected, failure.generated
        );
    }
    Ok(())
}
