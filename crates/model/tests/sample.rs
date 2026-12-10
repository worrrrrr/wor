use candle_core::{DType, Device};
use candle_nn::{VarBuilder, VarMap};
use wor_model::config::GptConfig;
use wor_model::model::TinyGpt;
use wor_model::sample::{Sampling, generate};
use wor_model::tokenizer::Vocab;

fn model() -> (TinyGpt, Vocab) {
    let dev = Device::Cpu;
    let text = "กขคงจฉชซญฎฏฐฑฒณ";
    let vocab = Vocab::build(text);
    let cfg = GptConfig {
        vocab_size: vocab.vocab_size(),
        n_layer: 1,
        n_head: 2,
        n_embd: 16,
        block_size: 8,
        dropout: 0.0,
    };
    let varmap = VarMap::new();
    let vb = VarBuilder::from_varmap(&varmap, DType::F32, &dev);
    let model = TinyGpt::new(&cfg, vb).unwrap();
    (model, vocab)
}

#[test]
fn generate_keeps_the_prompt_and_stops_at_max_new_tokens() {
    let (model, vocab) = model();
    let (prompt, _) = vocab.encode("กขค");
    let out = generate(
        &model,
        &prompt,
        5,
        &Sampling {
            temperature: 1.0,
            top_k: 4,
            top_p: 1.0,
            seed: 42,
        },
    )
    .unwrap();
    assert_eq!(out.len(), prompt.len() + 5);
    assert_eq!(&out[..prompt.len()], &prompt[..]);
    assert!(
        out[prompt.len()..]
            .iter()
            .all(|id| (*id as usize) < vocab.vocab_size())
    );
}

#[test]
fn generate_with_zero_new_tokens_returns_the_prompt() {
    let (model, vocab) = model();
    let (prompt, _) = vocab.encode("กขค");
    let out = generate(
        &model,
        &prompt,
        0,
        &Sampling {
            temperature: 1.0,
            top_k: 4,
            top_p: 1.0,
            seed: 1,
        },
    )
    .unwrap();
    assert_eq!(out, prompt);
}

#[test]
fn same_seed_produces_the_same_continuation() {
    let (model, vocab) = model();
    let (prompt, _) = vocab.encode("กขค");
    let a = generate(
        &model,
        &prompt,
        8,
        &Sampling {
            temperature: 0.8,
            top_k: 5,
            top_p: 0.9,
            seed: 9,
        },
    )
    .unwrap();
    let b = generate(
        &model,
        &prompt,
        8,
        &Sampling {
            temperature: 0.8,
            top_k: 5,
            top_p: 0.9,
            seed: 9,
        },
    )
    .unwrap();
    assert_eq!(a, b);
}
