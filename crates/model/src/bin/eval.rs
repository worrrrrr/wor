use std::path::PathBuf;

use anyhow::{Result, bail};
use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use clap::Parser;

use wor_model::config::GptConfig;
use wor_model::eval::{load_items, run};
use wor_model::model::TinyGpt;
use wor_model::sample::Sampling;
use wor_model::tokenizer::Vocab;

/// Score a checkpoint against a held-out eval JSONL.
#[derive(Parser, Debug)]
#[command(
    name = "eval",
    version,
    about = "Measure accuracy on a held-out eval file"
)]
struct Args {
    #[arg(long, default_value = "runs/tiny-th")]
    model: PathBuf,
    #[arg(long, default_value = "crates/model/data/eval.jsonl")]
    eval: PathBuf,
    #[arg(long, default_value_t = 24)]
    max_new: usize,
    #[arg(long, default_value_t = 10)]
    failures: usize,
    #[arg(long, default_value_t = 0.0)]
    temperature: f64,
    #[arg(long, default_value_t = 1)]
    top_k: usize,
    #[arg(long, default_value_t = 1.0)]
    top_p: f64,
    #[arg(long, default_value_t = 42)]
    seed: u64,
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
    varmap.load(args.model.join("model.safetensors"))?;

    let items = load_items(&args.eval)?;
    let sampling = Sampling {
        temperature: args.temperature,
        top_k: args.top_k,
        top_p: args.top_p,
        seed: args.seed,
    };
    let report = run(&model, &vocab, &items, args.max_new, &sampling)?;

    println!(
        "accuracy {}/{} ({:.1}%) | model={} eval={}",
        report.correct,
        report.total,
        report.accuracy() * 100.0,
        args.model.display(),
        args.eval.display()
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
