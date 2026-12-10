use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use wor_model::config::GptConfig;
use wor_model::model::TinyGpt;

fn tiny_config() -> GptConfig {
    GptConfig {
        vocab_size: 32,
        n_layer: 2,
        n_head: 2,
        n_embd: 16,
        block_size: 16,
        dropout: 0.0,
    }
}

#[test]
fn config_rejects_embedding_not_divisible_by_heads() {
    let mut cfg = tiny_config();
    cfg.n_embd = 17;
    assert!(cfg.validate().is_err());
}

#[test]
fn changing_a_future_token_leaves_earlier_logits_unchanged() {
    let dev = Device::Cpu;
    let cfg = tiny_config();
    let varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = TinyGpt::new(&cfg, vb).unwrap();

    let a = candle_core::Tensor::from_vec(vec![1u32, 2, 3, 4, 5, 6], (1, 6), &dev).unwrap();
    let b = candle_core::Tensor::from_vec(vec![1u32, 2, 3, 4, 5, 9], (1, 6), &dev).unwrap();

    let la = model.forward(&a, false).unwrap().squeeze(0).unwrap();
    let lb = model.forward(&b, false).unwrap().squeeze(0).unwrap();
    assert_eq!(la.dims(), &[6, cfg.vocab_size]);

    let prefix_a = la.narrow(0, 0, 5).unwrap();
    let prefix_b = lb.narrow(0, 0, 5).unwrap();
    let diff = (prefix_a - prefix_b)
        .unwrap()
        .abs()
        .unwrap()
        .max_all()
        .unwrap();
    let max_diff: f32 = diff.to_scalar().unwrap();
    assert!(max_diff < 1e-6, "prefix logits changed by {max_diff}");
}

#[test]
fn forward_returns_batch_sequence_vocab_logits() {
    let dev = Device::Cpu;
    let cfg = tiny_config();
    let varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = TinyGpt::new(&cfg, vb).unwrap();
    let ids = candle_core::Tensor::from_vec(vec![1u32, 2, 3], (1, 3), &dev).unwrap();
    let logits = model.forward(&ids, false).unwrap();
    assert_eq!(logits.dims(), &[1, 3, 32]);
}
