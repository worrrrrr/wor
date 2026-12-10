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

/// Train the tiny intent classifier on teacher-labelled router data.
#[derive(Parser, Debug)]
#[command(
    name = "train_router_clf",
    version,
    about = "Train a char n-gram intent classifier"
)]
struct Args {
    #[arg(long, default_value = "crates/model/data/router_train.jsonl")]
    train: PathBuf,
    #[arg(long, default_value = "runs/router_clf.json")]
    out: PathBuf,
    #[arg(long, default_value_t = 30)]
    epochs: usize,
    #[arg(long, default_value_t = 0.5)]
    lr: f32,
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let raw = std::fs::read_to_string(&args.train)
        .with_context(|| format!("cannot read {}", args.train.display()))?;
    let items: Vec<RouterItem> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;
    let samples: Vec<(String, String)> = items
        .into_iter()
        .map(|item| {
            let intent = item.plan.split('|').next().unwrap_or("unknown").to_string();
            (item.question, intent)
        })
        .collect();

    let model = IntentModel::train(&samples, args.epochs, args.lr, args.seed)?;
    let acc = model.train_accuracy(&samples);
    model.save(&args.out)?;
    println!(
        "samples={} labels={:?} dim={} train_accuracy={:.1}% -> {}",
        samples.len(),
        model.labels,
        model.dim,
        acc * 100.0,
        args.out.display()
    );
    Ok(())
}
