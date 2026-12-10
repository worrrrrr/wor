use anyhow::{Result, bail};
use candle_core::Tensor;
use rand::SeedableRng;
use rand::distributions::{Distribution, WeightedIndex};
use rand::rngs::StdRng;

use crate::model::TinyGpt;

#[derive(Debug, Clone, Copy)]
pub struct Sampling {
    pub temperature: f64,
    pub top_k: usize,
    pub top_p: f64,
    pub seed: u64,
}

impl Default for Sampling {
    fn default() -> Self {
        Self {
            temperature: 0.9,
            top_k: 40,
            top_p: 0.95,
            seed: 42,
        }
    }
}

fn pick(logits: &[f32], s: &Sampling, rng: &mut StdRng) -> u32 {
    if s.temperature <= 0.0 {
        let mut best = 0usize;
        for (i, &v) in logits.iter().enumerate() {
            if v > logits[best] {
                best = i;
            }
        }
        return best as u32;
    }

    let mut candidates: Vec<(usize, f32)> = logits.iter().copied().enumerate().collect();
    candidates.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
    let keep = if s.top_k == 0 {
        candidates.len()
    } else {
        s.top_k.min(candidates.len())
    };
    candidates.truncate(keep);

    let max = candidates[0].1;
    let mut weights: Vec<f32> = candidates
        .iter()
        .map(|(_, v)| ((*v - max) as f64 / s.temperature).exp() as f32)
        .collect();
    let sum: f32 = weights.iter().sum();
    for w in &mut weights {
        *w /= sum.max(1e-12);
    }

    if s.top_p > 0.0 && s.top_p < 1.0 {
        let mut cumulative = 0.0f32;
        let mut cutoff = weights.len();
        for (i, w) in weights.iter().enumerate() {
            cumulative += *w;
            if cumulative >= s.top_p as f32 {
                cutoff = i + 1;
                break;
            }
        }
        weights.truncate(cutoff.max(1));
        let sum: f32 = weights.iter().sum();
        for w in &mut weights {
            *w /= sum.max(1e-12);
        }
    }

    let dist = WeightedIndex::new(&weights).expect("valid sampling weights");
    candidates[dist.sample(rng)].0 as u32
}

/// Continue `prompt` for `max_new` tokens. The prompt is always preserved verbatim.
pub fn generate(model: &TinyGpt, prompt: &[u32], max_new: usize, s: &Sampling) -> Result<Vec<u32>> {
    if prompt.is_empty() {
        bail!("prompt must contain at least one token");
    }
    let block = model.config().block_size;
    let mut ids: Vec<u32> = prompt.to_vec();
    let mut rng = StdRng::seed_from_u64(s.seed);

    for _ in 0..max_new {
        let start = ids.len().saturating_sub(block);
        let ctx = &ids[start..];
        let input = Tensor::from_vec(ctx.to_vec(), (1, ctx.len()), model_device(model))?;
        let logits = model.forward(&input, false)?;
        let last = logits.squeeze(0)?.narrow(0, ctx.len() - 1, 1)?.squeeze(0)?;
        let row: Vec<f32> = last.to_vec1()?;
        ids.push(pick(&row, s, &mut rng));
    }
    Ok(ids)
}

fn model_device(model: &TinyGpt) -> &candle_core::Device {
    model.device()
}
