use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use wor_model::hybrid::Knowledge;
use wor_model::router::{build, to_router_items, to_text};

/// Build teacher-labelled (question -> plan) data with held-out paraphrase styles.
#[derive(Parser, Debug)]
#[command(
    name = "build_router",
    version,
    about = "Generate router SFT data from the deterministic teacher"
)]
struct Args {
    #[arg(long, default_value = "crates/model/data/corpus.txt")]
    corpus: PathBuf,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_mixed.txt")]
    out: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_train.jsonl")]
    train_jsonl: PathBuf,
    #[arg(long, default_value_t = 700_000)]
    general_chars: usize,
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let corpus = std::fs::read_to_string(&args.corpus)
        .with_context(|| format!("cannot read corpus {}", args.corpus.display()))?;
    let knowledge = Knowledge::load(&args.facts, &args.sentences)?;
    let (train, eval) = build(&knowledge, args.seed);

    let router_text = to_text(&train);
    let general: Vec<char> = corpus.chars().take(args.general_chars).collect();
    let router: Vec<char> = router_text.chars().collect();

    let mut mixed = String::with_capacity(router.len() + general.len());
    let (mut ri, mut gi) = (0usize, 0usize);
    while ri < router.len() || gi < general.len() {
        let re = (ri + 200_000).min(router.len());
        for c in &router[ri..re] {
            mixed.push(*c);
        }
        ri = re;
        let ge = (gi + 50_000).min(general.len());
        for c in &general[gi..ge] {
            mixed.push(*c);
        }
        gi = ge;
    }

    wor_model::io_util::atomic_write(&args.out, mixed.as_bytes())?;

    let items = to_router_items(&eval);
    let mut eval_text = String::new();
    for item in &items {
        eval_text.push_str(&serde_json::to_string(item)?);
        eval_text.push('\n');
    }
    wor_model::io_util::atomic_write(&args.eval, eval_text.as_bytes())?;

    let mut train_text = String::new();
    for item in &to_router_items(&train) {
        train_text.push_str(&serde_json::to_string(item)?);
        train_text.push('\n');
    }
    wor_model::io_util::atomic_write(&args.train_jsonl, train_text.as_bytes())?;

    println!(
        "train={} eval={} | router_chars={} general_chars={} total_chars={} -> {} , {}",
        train.len(),
        eval.len(),
        router.len(),
        general.len(),
        mixed.chars().count(),
        args.out.display(),
        args.eval.display()
    );
    Ok(())
}
