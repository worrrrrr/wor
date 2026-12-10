use std::path::PathBuf;
use std::time::Instant;

use anyhow::{Result, bail};
use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use clap::Parser;

use wor_model::config::GptConfig;
use wor_model::model::TinyGpt;
use wor_model::sample::{Sampling, generate};
use wor_model::tokenizer::Vocab;

/// Generate Thai text from a trained TinyGPT run directory.
#[derive(Parser, Debug)]
#[command(name = "generate", version, about = "Sample text from a TinyGPT run")]
struct Args {
    /// Run directory produced by train
    #[arg(long, default_value = "runs/tiny-th")]
    model: PathBuf,
    /// Prompt text
    #[arg(long, default_value = "ประเทศไทย")]
    prompt: String,
    #[arg(long, default_value_t = 200)]
    max_new: usize,
    #[arg(long, default_value_t = 0.9)]
    temperature: f64,
    #[arg(long, default_value_t = 40)]
    top_k: usize,
    #[arg(long, default_value_t = 0.95)]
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
                Ok(Device::new_cuda(0).context("CUDA device 0 is not available")?)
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

    let (prompt_ids, unknown) = vocab.encode(&args.prompt);
    if prompt_ids.is_empty() {
        bail!("prompt is empty after tokenization");
    }
    if unknown > 0 {
        eprintln!("warning: {unknown} prompt characters are unknown to this vocabulary");
    }

    let sampling = Sampling {
        temperature: args.temperature,
        top_k: args.top_k,
        top_p: args.top_p,
        seed: args.seed,
    };
    let start = Instant::now();
    let out = generate(&model, &prompt_ids, args.max_new, &sampling)?;
    let text = vocab.decode(&out);
    let secs = start.elapsed().as_secs_f64();

    println!("{text}");
    let new_tokens = out.len() - prompt_ids.len();
    println!(
        "--- {new_tokens} tokens in {secs:.2}s ({:.1} tok/s) | temp={} top_k={} top_p={} seed={}",
        new_tokens as f64 / secs.max(1e-9),
        args.temperature,
        args.top_k,
        args.top_p,
        args.seed
    );
    Ok(())
}
