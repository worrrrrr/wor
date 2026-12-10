use std::path::PathBuf;

use anyhow::{Context, Result, bail};
use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use clap::Parser;
use serde::{Deserialize, Serialize};

use wor_model::config::GptConfig;
use wor_model::hybrid::{Knowledge, Plan};
use wor_model::model::TinyGpt;
use wor_model::sample::{Sampling, generate};
use wor_model::tokenizer::Vocab;

#[derive(Debug, Serialize, Deserialize)]
struct RouterItem {
    question: String,
    plan: String,
}

/// Score the student router: exact plan, intent, and executed-answer accuracy.
#[derive(Parser, Debug)]
#[command(
    name = "eval_router",
    version,
    about = "Measure plan accuracy on held-out paraphrases"
)]
struct Args {
    #[arg(long, default_value = "runs/router")]
    model: PathBuf,
    #[arg(long, default_value = "crates/model/data/router_eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value = "crates/model/data/facts.tsv")]
    facts: PathBuf,
    #[arg(long, default_value = "crates/model/data/sentences.tsv")]
    sentences: PathBuf,
    #[arg(long, default_value_t = 40)]
    max_new: usize,
    #[arg(long, default_value_t = 12)]
    failures: usize,
    #[arg(long, default_value = "cpu")]
    device: String,
}

fn select_device(name: &str) -> Result<Device> {
    match name {
        "cpu" => Ok(Device::Cpu),
        "cuda" => {
            #[cfg(feature = "cuda")]
            {
                Ok(Device::new_cuda(0)
                    .map_err(|e| anyhow::anyhow!("CUDA device 0 is not available: {e}"))?)
            }
            #[cfg(not(feature = "cuda"))]
            {
                bail!("cuda support is not compiled; rebuild with --features cuda")
            }
        }
        other => bail!("unknown --device {other}; use cpu or cuda"),
    }
}

fn main() -> Result<()> {
    let args = Args::parse();
    let device = select_device(&args.device)?;
    let cfg = GptConfig::load(&args.model.join("config.json"))?;
    let vocab = Vocab::load(&args.model.join("vocab.json"))?;
    let mut varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &device);
    let model = TinyGpt::new(&cfg, vb)?;
    varmap
        .load(args.model.join("model.safetensors"))
        .context("no router checkpoint")?;
    let knowledge = Knowledge::load(&args.facts, &args.sentences)?;

    let raw = std::fs::read_to_string(&args.eval)
        .with_context(|| format!("cannot read {}", args.eval.display()))?;
    let items: Vec<RouterItem> = raw
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(serde_json::from_str)
        .collect::<std::result::Result<_, _>>()?;

    let sampling = Sampling {
        temperature: 0.0,
        top_k: 1,
        top_p: 1.0,
        seed: 42,
    };
    let (mut exact, mut intent_ok, mut answer_ok) = (0usize, 0usize, 0usize);
    let mut by_intent: std::collections::BTreeMap<String, (usize, usize)> = Default::default();
    let mut failures = Vec::new();

    for item in &items {
        let gold = Plan::parse_compact(&item.plan).context("bad gold plan")?;
        let prompt = format!("ถาม: {}\nแผน: ", item.question);
        let (ids, _) = vocab.encode(&prompt);
        let out = generate(&model, &ids, args.max_new, &sampling)?;
        let text = vocab.decode(&out[ids.len()..]);
        let line = text.lines().next().unwrap_or("").trim();
        let predicted = Plan::parse_compact(line);

        let is_exact = predicted.as_ref() == Some(&gold);
        let is_intent = predicted.as_ref().map(|p| p.intent()) == Some(gold.intent());
        let is_answer =
            predicted.as_ref().and_then(|p| knowledge.execute(p)) == knowledge.execute(&gold);

        if is_exact {
            exact += 1;
        }
        if is_intent {
            intent_ok += 1;
        }
        if is_answer {
            answer_ok += 1;
        }
        let entry = by_intent.entry(gold.intent().to_string()).or_default();
        entry.0 += 1;
        if is_exact {
            entry.1 += 1;
        }
        if !is_exact && failures.len() < args.failures {
            failures.push(format!(
                "MISS q={:?} want={} got={:?}",
                item.question, item.plan, line
            ));
        }
    }

    let total = items.len();
    println!(
        "plan exact {exact}/{total} ({:.1}%) | intent {intent_ok}/{total} ({:.1}%) | answer {answer_ok}/{total} ({:.1}%)",
        exact as f64 / total.max(1) as f64 * 100.0,
        intent_ok as f64 / total.max(1) as f64 * 100.0,
        answer_ok as f64 / total.max(1) as f64 * 100.0
    );
    for (intent, (n, ok)) in &by_intent {
        println!("  {intent:<10} exact {ok}/{n}");
    }
    for failure in failures {
        println!("{failure}");
    }
    Ok(())
}
