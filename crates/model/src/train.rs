use std::collections::HashMap;

use anyhow::Result;
use candle_core::{Device, Tensor, Var};

/// AdamW with persisted first/second moments and global-norm gradient clipping.
pub struct AdamW {
    names: Vec<String>,
    vars: Vec<Var>,
    m: Vec<Var>,
    v: Vec<Var>,
    step: usize,
    lr: f64,
    beta1: f64,
    beta2: f64,
    eps: f64,
    weight_decay: f64,
}

impl AdamW {
    pub fn new(vars: Vec<Var>, lr: f64) -> Result<Self> {
        let mut m = Vec::with_capacity(vars.len());
        let mut v = Vec::with_capacity(vars.len());
        for var in &vars {
            m.push(Var::zeros(var.shape(), var.dtype(), var.device())?);
            v.push(Var::zeros(var.shape(), var.dtype(), var.device())?);
        }
        Ok(Self {
            names: Vec::new(),
            vars,
            m,
            v,
            step: 0,
            lr,
            beta1: 0.9,
            beta2: 0.999,
            eps: 1e-8,
            weight_decay: 0.01,
        })
    }

    /// Build an optimizer whose state keys follow the VarMap names, so checkpoints
    /// stay valid regardless of HashMap iteration order.
    pub fn new_from_varmap(varmap: &candle_nn::VarMap, lr: f64) -> Result<Self> {
        let mut items: Vec<(String, Var)> = {
            let data = varmap.data().lock().unwrap();
            data.iter().map(|(k, v)| (k.clone(), v.clone())).collect()
        };
        items.sort_by(|a, b| a.0.cmp(&b.0));
        let names = items.iter().map(|(n, _)| n.clone()).collect();
        let vars = items.into_iter().map(|(_, v)| v).collect();
        let mut opt = Self::new(vars, lr)?;
        opt.names = names;
        Ok(opt)
    }

    fn name_of(&self, i: usize) -> String {
        self.names
            .get(i)
            .cloned()
            .unwrap_or_else(|| format!("var_{i}"))
    }

    pub fn lr(&self) -> f64 {
        self.lr
    }

    pub fn set_lr(&mut self, lr: f64) {
        self.lr = lr;
    }

    pub fn device(&self) -> &candle_core::Device {
        self.vars[0].device()
    }

    pub fn step_count(&self) -> usize {
        self.step
    }

    pub fn set_step_count(&mut self, step: usize) {
        self.step = step;
    }

    pub fn state(&self) -> HashMap<String, Tensor> {
        let mut map = HashMap::with_capacity(self.m.len() * 2);
        for (i, (m, v)) in self.m.iter().zip(self.v.iter()).enumerate() {
            let name = self.name_of(i);
            map.insert(format!("adam_m.{name}"), m.as_tensor().clone());
            map.insert(format!("adam_v.{name}"), v.as_tensor().clone());
        }
        map
    }

    pub fn load_state(&mut self, map: &HashMap<String, Tensor>) -> Result<()> {
        for (i, (m, v)) in self.m.iter().zip(self.v.iter()).enumerate() {
            let name = self.name_of(i);
            let mt = map
                .get(&format!("adam_m.{name}"))
                .ok_or_else(|| anyhow::anyhow!("optimizer state is missing adam_m.{name}"))?;
            let vt = map
                .get(&format!("adam_v.{name}"))
                .ok_or_else(|| anyhow::anyhow!("optimizer state is missing adam_v.{name}"))?;
            m.set(mt)?;
            v.set(vt)?;
        }
        Ok(())
    }
}

/// Run one backward + AdamW update and return the loss value.
pub fn clip_and_step(opt: &mut AdamW, loss: &Tensor, clip: f64) -> Result<f64> {
    let value = loss.to_scalar::<f32>()? as f64;
    if !value.is_finite() {
        anyhow::bail!("loss is not finite: {value}");
    }
    let grads = loss.backward()?;

    let mut sq = 0.0f64;
    for var in &opt.vars {
        if let Some(g) = grads.get(var) {
            let s: f32 = g.sqr()?.sum_all()?.to_scalar()?;
            sq += s as f64;
        }
    }
    let norm = sq.sqrt();
    let scale = if clip > 0.0 && norm > clip {
        clip / (norm + 1e-12)
    } else {
        1.0
    };

    opt.step += 1;
    let b1 = opt.beta1;
    let b2 = opt.beta2;
    let bias_m = 1.0 / (1.0 - b1.powi(opt.step as i32));
    let bias_v = 1.0 / (1.0 - b2.powi(opt.step as i32));
    let lr = opt.lr;
    let decay = 1.0 - lr * opt.weight_decay;

    for i in 0..opt.vars.len() {
        let var = &opt.vars[i];
        if let Some(g) = grads.get(var) {
            let g = (g * scale)?;
            let next_m = ((opt.m[i].as_tensor() * b1)? + (&g * (1.0 - b1))?)?;
            let next_v = ((opt.v[i].as_tensor() * b2)? + (g.sqr()? * (1.0 - b2))?)?;
            let m_hat = (&next_m * bias_m)?;
            let v_hat = (&next_v * bias_v)?;
            let update = (m_hat / (v_hat.sqrt()? + opt.eps)?)?;
            let next = ((var.as_tensor() * decay)? - (update * lr)?)?;
            opt.m[i].set(&next_m)?;
            opt.v[i].set(&next_v)?;
            var.set(&next)?;
        }
    }
    Ok(value)
}

/// Linear warmup followed by cosine decay to `base_lr * min_ratio`.
pub fn cosine_lr(step: usize, total: usize, warmup: usize, base_lr: f64, min_ratio: f64) -> f64 {
    if step < warmup {
        return base_lr * (step + 1) as f64 / warmup.max(1) as f64;
    }
    let span = total.saturating_sub(warmup).max(1);
    let progress = ((step - warmup) as f64 / span as f64).min(1.0);
    let cos = 0.5 * (1.0 + (std::f64::consts::PI * progress).cos());
    base_lr * (min_ratio + (1.0 - min_ratio) * cos)
}

/// Evaluate mean cross-entropy over up to `batches` validation batches.
pub fn evaluate(
    model: &crate::model::TinyGpt,
    corpus: &crate::data::Corpus,
    batch_size: usize,
    block_size: usize,
    batches: usize,
    rng: &mut impl rand::Rng,
    device: &Device,
) -> Result<f64> {
    let mut total = 0.0f64;
    let mut count = 0usize;
    for _ in 0..batches {
        let (x, y) = corpus.batch_on(false, batch_size, block_size, rng, device)?;
        let logits = model.forward(&x, false)?;
        let v = logits.dim(2)?;
        let loss = candle_nn::loss::cross_entropy(
            &logits.reshape((batch_size * block_size, v))?,
            &y.reshape(batch_size * block_size)?,
        )?;
        total += loss.to_scalar::<f32>()? as f64;
        count += 1;
    }
    Ok(total / count.max(1) as f64)
}
