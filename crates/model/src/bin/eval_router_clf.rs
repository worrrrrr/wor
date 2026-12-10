use std::collections::BTreeMap;
use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;
use serde::Deserialize;

use wor_model::classifier::IntentModel;

#[derive(Debug, Deserialize)]
struct RouterItem {
    question: String,
    plan: String,
}

#[derive(Debug, Deserialize)]
struct ProbeItem {
    question: String,
    intent: String,
}

/// Evaluate the intent classifier on held-out paraphrases and an optional probe set.
#[derive(Parser, Debug)]
#[command(
    name = "eval_router_clf",
    version,
    about = "Intent accuracy + confusion table"
)]
struct Args {
    #[arg(long, default_value = "runs/router_clf.json")]
    model: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_intent_probe.jsonl")]
    probe: PathBuf,
    #[arg(long, default_value_t = 10)]
    failures: usize,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let model = IntentModel::load(&args.model)?;

    let raw = std::fs::read_to_string(&args.eval)
        .with_context(|| format!("cannot read {}", args.eval.display()))?;
    let items: Vec<RouterItem> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;

    let mut correct = 0usize;
    let mut confusion: BTreeMap<(String, String), usize> = BTreeMap::new();
    let mut failures = Vec::new();
    for item in &items {
        let gold = item.plan.split('|').next().unwrap_or("unknown").to_string();
        let (pred, confidence) = model.predict(&item.question);
        if pred == gold {
            correct += 1;
        } else if failures.len() < args.failures {
            failures.push(format!(
                "MISS q={:?} want={} got={} ({:.2})",
                item.question, gold, pred, confidence
            ));
        }
        *confusion.entry((gold, pred.to_string())).or_default() += 1;
    }
    let total = items.len();
    println!(
        "intent accuracy {correct}/{total} ({:.1}%) | model={}",
        correct as f64 / total.max(1) as f64 * 100.0,
        args.model.display()
    );
    for ((gold, pred), count) in &confusion {
        if gold != pred {
            println!("  confusion gold={gold} pred={pred} n={count}");
        }
    }
    for failure in failures {
        println!("{failure}");
    }

    if args.probe.exists() {
        let raw = std::fs::read_to_string(&args.probe)?;
        let probes: Vec<ProbeItem> = raw
            .lines()
            .filter(|l| !l.trim().is_empty())
            .map(serde_json::from_str)
            .collect::<std::result::Result<_, _>>()?;
        let mut ok = 0usize;
        println!("-- probe --");
        for probe in &probes {
            let (pred, confidence) = model.predict(&probe.question);
            if pred == probe.intent {
                ok += 1;
            }
            println!(
                "  {} want={} got={} ({:.2}) q={:?}",
                if pred == probe.intent { "OK  " } else { "MISS" },
                probe.intent,
                pred,
                confidence,
                probe.question
            );
        }
        println!("probe accuracy {ok}/{}", probes.len());
    }
    Ok(())
}
