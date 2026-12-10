use std::collections::BTreeSet;
use std::path::Path;

use anyhow::{Context, Result, bail};
use rand::SeedableRng;
use rand::rngs::StdRng;
use rand::seq::SliceRandom;
use serde::{Deserialize, Serialize};

pub const FEATURE_DIM: usize = 4096;

fn fnv1a(bytes: &[u8]) -> usize {
    let mut hash: u64 = 0xcbf29ce484222325;
    for b in bytes {
        hash ^= *b as u64;
        hash = hash.wrapping_mul(0x100000001b3);
    }
    (hash >> 32) as usize
}

fn normalize(question: &str) -> String {
    question
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_alphanumeric() || ('\u{0E00}'..='\u{0E7F}').contains(&c) || c.is_whitespace() {
                c
            } else {
                ' '
            }
        })
        .collect()
}

/// Character 1-3 gram hashing, L2 normalised.
pub fn features(question: &str) -> Vec<(usize, f32)> {
    let chars: Vec<char> = normalize(question).chars().collect();
    let mut out = Vec::new();
    for n in 1..=3 {
        if chars.len() < n {
            continue;
        }
        for window in chars.windows(n) {
            let gram: String = window.iter().collect();
            out.push((fnv1a(gram.as_bytes()) % FEATURE_DIM, 1.0));
        }
    }
    let scale = 1.0 / (out.len().max(1) as f32).sqrt();
    for (_, value) in &mut out {
        *value *= scale;
    }
    out
}

/// Multinomial logistic regression trained with sparse AdaGrad.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct IntentModel {
    pub labels: Vec<String>,
    pub dim: usize,
    pub weights: Vec<f32>,
    pub bias: Vec<f32>,
}

impl IntentModel {
    pub fn train(samples: &[(String, String)], epochs: usize, lr: f32, seed: u64) -> Result<Self> {
        if samples.is_empty() {
            bail!("no training samples");
        }
        let labels: Vec<String> = samples
            .iter()
            .map(|(_, label)| label.clone())
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        let k = labels.len();
        if k < 2 {
            bail!("need at least two labels");
        }
        let index: std::collections::HashMap<&str, usize> = labels
            .iter()
            .enumerate()
            .map(|(i, l)| (l.as_str(), i))
            .collect();

        let mut weights = vec![0f32; FEATURE_DIM * k];
        let mut bias = vec![0f32; k];
        let mut w_acc = vec![1e-8f32; FEATURE_DIM * k];
        let mut b_acc = vec![1e-8f32; k];

        let mut rng = StdRng::seed_from_u64(seed);
        let mut order: Vec<usize> = (0..samples.len()).collect();

        for _ in 0..epochs {
            order.shuffle(&mut rng);
            for &i in &order {
                let (question, label) = &samples[i];
                let target = index[label.as_str()];
                let feats = features(question);
                let mut scores = bias.clone();
                for (f, x) in &feats {
                    let base = f * k;
                    for c in 0..k {
                        scores[c] += weights[base + c] * x;
                    }
                }
                let max = scores.iter().cloned().fold(f32::MIN, f32::max);
                let mut sum = 0f32;
                for s in &mut scores {
                    *s = (*s - max).exp();
                    sum += *s;
                }
                for s in &mut scores {
                    *s /= sum.max(1e-12);
                }
                for c in 0..k {
                    let g = scores[c] - if c == target { 1.0 } else { 0.0 };
                    if g.abs() < 1e-8 {
                        continue;
                    }
                    b_acc[c] += g * g;
                    bias[c] -= lr * g / b_acc[c].sqrt();
                    for (f, x) in &feats {
                        let idx = f * k + c;
                        let gx = g * x;
                        w_acc[idx] += gx * gx;
                        weights[idx] -= lr * gx / w_acc[idx].sqrt();
                    }
                }
            }
        }

        Ok(Self {
            labels,
            dim: FEATURE_DIM,
            weights,
            bias,
        })
    }

    pub fn predict(&self, question: &str) -> (&str, f32) {
        let k = self.labels.len();
        let mut scores = self.bias.clone();
        for (f, x) in features(question) {
            let base = f * k;
            for c in 0..k {
                scores[c] += self.weights[base + c] * x;
            }
        }
        let max = scores.iter().cloned().fold(f32::MIN, f32::max);
        let mut sum = 0f32;
        for s in &mut scores {
            *s = (*s - max).exp();
            sum += *s;
        }
        let mut best = 0usize;
        for (i, s) in scores.iter().enumerate() {
            if *s > scores[best] {
                best = i;
            }
        }
        (self.labels[best].as_str(), scores[best] / sum.max(1e-12))
    }

    pub fn save(&self, path: &Path) -> Result<()> {
        let json = serde_json::to_vec(self)?;
        crate::io_util::atomic_write(path, &json)
    }

    pub fn load(path: &Path) -> Result<Self> {
        let raw = std::fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        let model: Self = serde_json::from_slice(&raw)?;
        if model.dim != FEATURE_DIM || model.weights.len() != model.dim * model.labels.len() {
            bail!("model shape does not match FEATURE_DIM {FEATURE_DIM}");
        }
        Ok(model)
    }

    pub fn train_accuracy(&self, samples: &[(String, String)]) -> f32 {
        let correct = samples
            .iter()
            .filter(|(q, label)| self.predict(q).0 == label.as_str())
            .count();
        correct as f32 / samples.len().max(1) as f32
    }
}
