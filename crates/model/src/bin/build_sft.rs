use std::path::PathBuf;

use anyhow::{Context, Result};
use clap::Parser;

use wor_model::synth::{eval_items, load_facts, load_sentences, to_text, train_pairs};

/// Build a 70/30 mixed SFT corpus and a held-out eval JSONL from checked-in facts.
#[derive(Parser, Debug)]
#[command(
    name = "build_sft",
    version,
    about = "Generate Thai Q&A/SFT data and a held-out eval set"
)]
struct Args {
    #[arg(long, default_value = "crates/model/data/corpus.txt")]
    corpus: PathBuf,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value = "crates/model/data/mixed.txt")]
    out: PathBuf,
    #[arg(long, default_value = "crates/model/data/eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value_t = 4_000_000)]
    general_chars: usize,
    #[arg(long, default_value_t = 1_500_000)]
    sft_chars: usize,
    #[arg(long, default_value_t = 42)]
    seed: u64,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let corpus = std::fs::read_to_string(&args.corpus).with_context(|| {
        format!(
            "cannot read corpus {}; run prepare_data first",
            args.corpus.display()
        )
    })?;
    let facts = load_facts(&args.facts)?;
    let sentences = load_sentences(&args.sentences)?;

    let pairs = train_pairs(&facts, &sentences, args.seed);
    let sft = to_text(&pairs);
    let items = eval_items(&facts, &sentences, args.seed);

    let general: Vec<char> = corpus.chars().take(args.general_chars).collect();
    let sft_all: Vec<char> = sft.chars().collect();
    let mut sft_cycle: Vec<char> = Vec::with_capacity(args.sft_chars.max(1));
    while sft_cycle.len() < args.sft_chars && !sft_all.is_empty() {
        let take = (args.sft_chars - sft_cycle.len()).min(sft_all.len());
        sft_cycle.extend_from_slice(&sft_all[..take]);
    }

    let mut mixed = String::with_capacity(general.len() + sft_cycle.len());
    let (mut gi, mut si) = (0usize, 0usize);
    while gi < general.len() || si < sft_cycle.len() {
        let ge = (gi + 100_000).min(general.len());
        for c in &general[gi..ge] {
            mixed.push(*c);
        }
        gi = ge;
        let se = (si + 50_000).min(sft_cycle.len());
        for c in &sft_cycle[si..se] {
            mixed.push(*c);
        }
        si = se;
    }

    wor_model::io_util::atomic_write(&args.out, mixed.as_bytes())?;

    let mut eval_text = String::new();
    for item in &items {
        eval_text.push_str(&serde_json::to_string(item)?);
        eval_text.push('\n');
    }
    wor_model::io_util::atomic_write(&args.eval, eval_text.as_bytes())?;

    println!(
        "facts={} sentences={} train_pairs={} eval_items={} | general_chars={} sft_chars={} total_chars={} -> {} , {}",
        facts.len(),
        sentences.len(),
        pairs.len(),
        items.len(),
        general.len(),
        sft_cycle.len(),
        mixed.chars().count(),
        args.out.display(),
        args.eval.display()
    );
    Ok(())
}
