use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use rand::SeedableRng;
use rand::rngs::StdRng;
use wor_model::config::GptConfig;
use wor_model::data::Corpus;
use wor_model::model::TinyGpt;
use wor_model::tokenizer::Vocab;
use wor_model::train::{AdamW, clip_and_step, cosine_lr};

fn setup() -> (TinyGpt, VarMap, Corpus) {
    let text: String = "abcabcabc ".repeat(400);
    let vocab = Vocab::build(&text);
    let (ids, _) = vocab.encode(&text);
    let corpus = Corpus::from_ids(ids, 0.1);
    let dev = Device::Cpu;
    let cfg = GptConfig {
        vocab_size: vocab.vocab_size(),
        n_layer: 2,
        n_head: 2,
        n_embd: 32,
        block_size: 16,
        dropout: 0.0,
    };
    let varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = TinyGpt::new(&cfg, vb).unwrap();
    (model, varmap, corpus)
}

#[test]
fn repeated_adamw_steps_reduce_loss_on_one_overfit_batch() {
    let (model, varmap, corpus) = setup();
    let dev = Device::Cpu;
    let mut rng = StdRng::seed_from_u64(3);
    let (x, y) = corpus.batch(true, 4, 16, &mut rng).unwrap();
    let mut opt = AdamW::new(varmap.all_vars(), 0.01).unwrap();

    let mut first = f64::NAN;
    let mut best = f64::INFINITY;
    for step in 0..40 {
        let logits = model.forward(&x, true).unwrap();
        let vocab_size = logits.dim(2).unwrap();
        let flat = logits.reshape((4 * 16, vocab_size)).unwrap();
        let targets = y.reshape(4 * 16).unwrap();
        let loss = candle_nn::loss::cross_entropy(&flat, &targets).unwrap();
        let value = loss.to_scalar::<f32>().unwrap() as f64;
        if step == 0 {
            first = value;
        }
        best = best.min(value);
        clip_and_step(&mut opt, &loss, 1.0).unwrap();
    }
    assert!(first.is_finite() && best.is_finite());
    assert!(
        best < first * 0.9,
        "loss did not fall: first={first} best={best}"
    );
    let _ = dev;
}

#[test]
fn checkpoint_roundtrip_restores_logits_and_step() {
    use wor_model::checkpoint::{self, CheckpointMeta};

    let (model, varmap, _corpus) = setup();
    let dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join(format!("target/test-tmp/ckpt-{}", std::process::id()));
    let opt = AdamW::new_from_varmap(&varmap, 0.01).unwrap();
    let meta = CheckpointMeta {
        step: 7,
        best_val: Some(1.5),
        param_count: 1,
        tokens_seen: 70,
    };
    checkpoint::save(&dir, &varmap, Some(&opt), &meta).unwrap();
    assert!(dir.join("model.safetensors").exists());
    assert!(dir.join("optimizer.safetensors").exists());

    let cfg = model.config().clone();
    let dev = Device::Cpu;
    let mut varmap2 = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap2, DType::F32, &dev);
    let model2 = TinyGpt::new(&cfg, vb).unwrap();
    let mut opt2 = AdamW::new_from_varmap(&varmap2, 0.01).unwrap();
    let meta2 = checkpoint::load(&dir, &mut varmap2, Some(&mut opt2)).unwrap();
    assert_eq!(meta2.step, 7);

    let ids = candle_core::Tensor::from_vec(vec![1u32, 2, 3, 4], (1, 4), &dev).unwrap();
    let a = model.forward(&ids, false).unwrap();
    let b = model2.forward(&ids, false).unwrap();
    let diff: f32 = (a - b)
        .unwrap()
        .abs()
        .unwrap()
        .max_all()
        .unwrap()
        .to_scalar()
        .unwrap();
    assert!(diff < 1e-6, "checkpoint logits differ by {diff}");
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn cosine_schedule_decays_but_stays_above_the_minimum_ratio() {
    let warm = cosine_lr(0, 1000, 100, 1.0, 0.1);
    assert!(warm <= 0.011, "warmup should start near zero: {warm}");
    let mid = cosine_lr(500, 1000, 100, 1.0, 0.1);
    let end = cosine_lr(999, 1000, 100, 1.0, 0.1);
    assert!(end < mid && mid < 1.0);
    assert!(
        (end - 0.1).abs() < 1e-3,
        "end should approach the minimum ratio: {end}"
    );
    let constant = cosine_lr(500, 1000, 0, 1.0, 1.0);
    assert!(
        (constant - 1.0).abs() < 1e-9,
        "min ratio 1.0 must be constant: {constant}"
    );
}
