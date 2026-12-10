use std::io::Write;
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Instant;

use anyhow::{Context, Result, bail};
use candle_core::Device;
use candle_nn::{VarBuilder, VarMap};
use clap::Parser;
use rand::SeedableRng;
use rand::rngs::StdRng;

use wor_model::checkpoint::{self, CheckpointMeta};
use wor_model::config::GptConfig;
use wor_model::data::Corpus;
use wor_model::model::TinyGpt;
use wor_model::tokenizer::Vocab;
use wor_model::train::{AdamW, clip_and_step, cosine_lr, evaluate};

/// Train TinyGPT from scratch on a character-level Thai corpus.
#[derive(Parser, Debug)]
#[command(
    name = "train",
    version,
    about = "Train TinyGPT on a Thai corpus (CPU by default)"
)]
struct Args {
    /// Tokenized corpus text file (see prepare_data)
    #[arg(long, default_value = "crates/model/data/corpus.txt")]
    data: PathBuf,
    /// Run directory for config, vocab, weights, metrics
    #[arg(long, default_value = "runs/tiny-th")]
    out: PathBuf,
    /// Total optimizer steps (including resumed ones)
    #[arg(long, default_value_t = 1500)]
    steps: usize,
    #[arg(long, default_value_t = 16)]
    batch_size: usize,
    #[arg(long, default_value_t = 128)]
    block_size: usize,
    #[arg(long, default_value_t = 3e-3)]
    lr: f64,
    #[arg(long, default_value_t = 4)]
    n_layer: usize,
    #[arg(long, default_value_t = 4)]
    n_head: usize,
    #[arg(long, default_value_t = 128)]
    n_embd: usize,
    #[arg(long, default_value_t = 0.0)]
    dropout: f64,
    #[arg(long, default_value_t = 0.05)]
    val_ratio: f64,
    #[arg(long, default_value_t = 1337)]
    seed: u64,
    #[arg(long, default_value = "cpu")]
    device: String,
    /// Resume from --out (config, vocab, weights and optimizer state)
    #[arg(long)]
    resume: bool,
    #[arg(long, default_value_t = 100)]
    warmup: usize,
    /// Final LR as a fraction of --lr; 1.0 gives a constant LR (fine-tuning)
    #[arg(long, default_value_t = 0.1)]
    min_lr_ratio: f64,
    #[arg(long, default_value_t = 100)]
    eval_every: usize,
    #[arg(long, default_value_t = 8)]
    eval_batches: usize,
    #[arg(long, default_value_t = 20)]
    log_every: usize,
    #[arg(long, default_value_t = 250)]
    save_every: usize,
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
    std::fs::create_dir_all(&args.out)?;

    let stop = Arc::new(AtomicBool::new(false));
    {
        let stop = stop.clone();
        ctrlc::set_handler(move || stop.store(true, Ordering::SeqCst))?;
    }

    let text = std::fs::read_to_string(&args.data).with_context(|| {
        format!(
            "cannot read corpus {}; run prepare_data first",
            args.data.display()
        )
    })?;

    let (cfg, vocab, corpus) = if args.resume {
        let cfg = GptConfig::load(&args.out.join("config.json"))?;
        let vocab = Vocab::load(&args.out.join("vocab.json"))?;
        let (corpus, _unknown) = Corpus::from_text(&vocab, &text, args.val_ratio);
        (cfg, vocab, corpus)
    } else {
        let vocab = Vocab::build(&text);
        let (corpus, unknown) = Corpus::from_text(&vocab, &text, args.val_ratio);
        if corpus.train_len() < args.block_size + 1 {
            bail!(
                "corpus has {} train tokens; need at least {} (block_size+1)",
                corpus.train_len(),
                args.block_size + 1
            );
        }
        let cfg = GptConfig {
            vocab_size: vocab.vocab_size(),
            n_layer: args.n_layer,
            n_head: args.n_head,
            n_embd: args.n_embd,
            block_size: args.block_size,
            dropout: args.dropout,
        };
        cfg.validate()?;
        cfg.save(&args.out.join("config.json"))?;
        vocab.save(&args.out.join("vocab.json"))?;
        if unknown > 0 {
            println!("unknown characters mapped to <unk>: {unknown}");
        }
        (cfg, vocab, corpus)
    };

    let mut varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, candle_core::DType::F32, &device);
    let model = TinyGpt::new(&cfg, vb)?;
    let mut opt = AdamW::new_from_varmap(&varmap, args.lr)?;

    let mut start_step = 0usize;
    let mut tokens_seen = 0u64;
    let mut best = None;
    if args.resume {
        let meta = checkpoint::load(&args.out, &mut varmap, Some(&mut opt))?;
        start_step = meta.step;
        tokens_seen = meta.tokens_seen;
        best = meta.best_val;
    }

    println!(
        "device={} params={} vocab={} tokens=train {} / val {} | block={} batch={} steps={} -> {}",
        args.device,
        cfg.param_count(),
        cfg.vocab_size,
        corpus.train_len(),
        corpus.val_len(),
        cfg.block_size,
        args.batch_size,
        args.steps,
        args.out.display()
    );
    if start_step >= args.steps {
        println!(
            "nothing to do: checkpoint is already at step {start_step} of {}",
            args.steps
        );
        return Ok(());
    }

    let mut rng = StdRng::seed_from_u64(args.seed.wrapping_add(start_step as u64));
    let start = Instant::now();
    let mut completed = start_step;
    let mut run_tokens = 0u64;

    for step in start_step..args.steps {
        if stop.load(Ordering::SeqCst) {
            println!("interrupt received: saving checkpoint at step {completed}");
            break;
        }
        let lr = cosine_lr(step, args.steps, args.warmup, args.lr, args.min_lr_ratio);
        opt.set_lr(lr);
        let (x, y) = corpus.batch_on(true, args.batch_size, args.block_size, &mut rng, &device)?;
        let logits = model.forward(&x, true)?;
        let vocab_size = logits.dim(2)?;
        let loss = candle_nn::loss::cross_entropy(
            &logits.reshape((args.batch_size * args.block_size, vocab_size))?,
            &y.reshape(args.batch_size * args.block_size)?,
        )?;
        let train_loss = clip_and_step(&mut opt, &loss, 1.0)?;
        let batch_tokens = (args.batch_size * args.block_size) as u64;
        tokens_seen += batch_tokens;
        run_tokens += batch_tokens;
        completed = step + 1;

        let mut line = String::new();
        if step % args.log_every == 0 {
            let elapsed = start.elapsed().as_secs_f64();
            let tok_s = run_tokens as f64 / elapsed.max(1e-9);
            line.push_str(&format!(
                "step {}/{} | loss {train_loss:.4} | lr {lr:.6} | {tok_s:.0} tok/s | {elapsed:.1}s",
                step + 1,
                args.steps
            ));
        }

        if step % args.eval_every == 0 || step + 1 == args.steps {
            let val = evaluate(
                &model,
                &corpus,
                args.batch_size,
                args.block_size,
                args.eval_batches,
                &mut rng,
                &device,
            )?;
            if best.map_or(true, |b| val < b) {
                best = Some(val);
                checkpoint::save(
                    &args.out,
                    &varmap,
                    Some(&opt),
                    &CheckpointMeta {
                        step: completed,
                        best_val: best,
                        param_count: cfg.param_count(),
                        tokens_seen,
                    },
                )?;
            }
            if line.is_empty() {
                line.push_str(&format!("step {}/{}", step + 1, args.steps));
            }
            line.push_str(&format!(" | val {val:.4}"));
        }

        if !line.is_empty() {
            println!("{line}");
            std::io::stdout().flush().ok();
        }

        if (step + 1) % args.save_every == 0 {
            checkpoint::save(
                &args.out,
                &varmap,
                Some(&opt),
                &CheckpointMeta {
                    step: completed,
                    best_val: best,
                    param_count: cfg.param_count(),
                    tokens_seen,
                },
            )?;
        }
    }

    let val = evaluate(
        &model,
        &corpus,
        args.batch_size,
        args.block_size,
        args.eval_batches,
        &mut rng,
        &device,
    )?;
    checkpoint::save(
        &args.out,
        &varmap,
        Some(&opt),
        &CheckpointMeta {
            step: completed,
            best_val: best,
            param_count: cfg.param_count(),
            tokens_seen,
        },
    )?;
    println!(
        "saved {} | step {completed} | val {val:.4} | ppl {:.2} | tokens {tokens_seen} | best {:.4}",
        args.out.display(),
        val.exp(),
        best.unwrap_or(f64::NAN)
    );
    let _ = vocab;
    Ok(())
}
