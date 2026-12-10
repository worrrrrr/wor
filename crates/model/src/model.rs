use candle_core::{D, DType, Device, Module, Result, Tensor};
use candle_nn::{Init, Linear, RmsNorm, VarBuilder, linear_no_bias, ops, rms_norm};

use crate::config::GptConfig;

const RMS_EPS: f64 = 1e-5;

struct Block {
    ln1: RmsNorm,
    qkv: Linear,
    out: Linear,
    ln2: RmsNorm,
    gate: Linear,
    up: Linear,
    down: Linear,
    n_head: usize,
    n_embd: usize,
    dropout: f64,
}

impl Block {
    fn new(cfg: &GptConfig, vb: VarBuilder) -> Result<Self> {
        let d = cfg.n_embd;
        Ok(Self {
            ln1: rms_norm(d, RMS_EPS, vb.pp("ln_1"))?,
            qkv: linear_no_bias(d, 3 * d, vb.pp("qkv"))?,
            out: linear_no_bias(d, d, vb.pp("proj"))?,
            ln2: rms_norm(d, RMS_EPS, vb.pp("ln_2"))?,
            gate: linear_no_bias(d, 4 * d, vb.pp("mlp_gate"))?,
            up: linear_no_bias(d, 4 * d, vb.pp("mlp_up"))?,
            down: linear_no_bias(4 * d, d, vb.pp("mlp_down"))?,
            n_head: cfg.n_head,
            n_embd: d,
            dropout: cfg.dropout,
        })
    }

    fn forward(
        &self,
        x: &Tensor,
        cos: &Tensor,
        sin: &Tensor,
        mask: &Tensor,
        train: bool,
    ) -> Result<Tensor> {
        let (b, t, _) = x.dims3()?;
        let d = self.n_embd;
        let nh = self.n_head;
        let hd = d / nh;

        let h = self.ln1.forward(x)?;
        let qkv = self.qkv.forward(&h)?;
        let q = qkv
            .narrow(D::Minus1, 0, d)?
            .reshape((b, t, nh, hd))?
            .transpose(1, 2)?
            .contiguous()?;
        let k = qkv
            .narrow(D::Minus1, d, d)?
            .reshape((b, t, nh, hd))?
            .transpose(1, 2)?
            .contiguous()?;
        let v = qkv
            .narrow(D::Minus1, 2 * d, d)?
            .reshape((b, t, nh, hd))?
            .transpose(1, 2)?
            .contiguous()?;

        let q = apply_rope(&q, cos, sin)?;
        let k = apply_rope(&k, cos, sin)?;

        let scale = (hd as f64).sqrt();
        let att = (q.matmul(&k.transpose(2, 3)?.contiguous()?)? / scale)?;
        let att = att.broadcast_add(mask)?;
        let att = ops::softmax(&att, D::Minus1)?;
        let att = if train && self.dropout > 0.0 {
            ops::dropout(&att, self.dropout as f32)?
        } else {
            att
        };

        let ctx = att.matmul(&v)?;
        let ctx = ctx.transpose(1, 2)?.contiguous()?.reshape((b, t, d))?;
        let x = (x + self.out.forward(&ctx)?)?;

        let h = self.ln2.forward(&x)?;
        let gate = ops::silu(&self.gate.forward(&h)?)?;
        let up = self.up.forward(&h)?;
        let ff = self.down.forward(&(gate * up)?)?;
        x + ff
    }
}

/// RoPE with the rotate-half convention: pair i with i + head_dim/2.
fn apply_rope(x: &Tensor, cos: &Tensor, sin: &Tensor) -> Result<Tensor> {
    let d = x.dim(D::Minus1)?;
    let half = d / 2;
    let x1 = x.narrow(D::Minus1, 0, half)?;
    let x2 = x.narrow(D::Minus1, half, half)?;
    let rotated = Tensor::cat(&[x2.neg()?, x1], D::Minus1)?;
    x.broadcast_mul(cos)? + rotated.broadcast_mul(sin)?
}

fn rope_tables(cfg: &GptConfig, device: &Device) -> Result<(Tensor, Tensor)> {
    let d = cfg.n_embd / cfg.n_head;
    let half = d / 2;
    let mut cos = vec![0f32; cfg.block_size * d];
    let mut sin = vec![0f32; cfg.block_size * d];
    for pos in 0..cfg.block_size {
        for i in 0..half {
            let freq = 1.0f64 / 10_000f64.powf((2 * i) as f64 / d as f64);
            let (s, c) = (pos as f64 * freq).sin_cos();
            cos[pos * d + i] = c as f32;
            cos[pos * d + i + half] = c as f32;
            sin[pos * d + i] = s as f32;
            sin[pos * d + i + half] = s as f32;
        }
    }
    Ok((
        Tensor::from_vec(cos, (cfg.block_size, d), device)?,
        Tensor::from_vec(sin, (cfg.block_size, d), device)?,
    ))
}

fn causal_mask(t: usize, device: &Device) -> Result<Tensor> {
    let mut mask = vec![f32::NEG_INFINITY; t * t];
    for i in 0..t {
        for j in 0..=i {
            mask[i * t + j] = 0.0;
        }
    }
    Tensor::from_vec(mask, (t, t), device)
}

/// Decoder-only GPT with tied input/output embeddings.
pub struct TinyGpt {
    tok_emb: Tensor,
    blocks: Vec<Block>,
    ln_f: RmsNorm,
    cos: Tensor,
    sin: Tensor,
    cfg: GptConfig,
}

impl TinyGpt {
    pub fn new(cfg: &GptConfig, vb: VarBuilder) -> Result<Self> {
        if let Err(err) = cfg.validate() {
            candle_core::bail!("invalid config: {err}");
        }
        let device = vb.device().clone();
        let d = cfg.n_embd;
        let tok_emb = vb.get_with_hints(
            (cfg.vocab_size, d),
            "tok_emb",
            Init::Randn {
                mean: 0.0,
                stdev: 0.02,
            },
        )?;
        let mut blocks = Vec::with_capacity(cfg.n_layer);
        for i in 0..cfg.n_layer {
            blocks.push(Block::new(cfg, vb.pp(format!("blocks.{i}")))?);
        }
        let ln_f = rms_norm(d, RMS_EPS, vb.pp("ln_f"))?;
        let (cos, sin) = rope_tables(cfg, &device)?;
        Ok(Self {
            tok_emb,
            blocks,
            ln_f,
            cos,
            sin,
            cfg: cfg.clone(),
        })
    }

    pub fn device(&self) -> &Device {
        self.tok_emb.device()
    }

    pub fn config(&self) -> &GptConfig {
        &self.cfg
    }

    pub fn forward(&self, ids: &Tensor, train: bool) -> Result<Tensor> {
        let (b, t) = ids.dims2()?;
        if t > self.cfg.block_size {
            candle_core::bail!(
                "sequence length {t} exceeds block_size {}",
                self.cfg.block_size
            );
        }
        if ids.dtype() != DType::U32 {
            candle_core::bail!("token ids must be u32, got {:?}", ids.dtype());
        }
        let device = ids.device();
        let d = self.cfg.n_embd;
        let hd = d / self.cfg.n_head;

        let cos = self.cos.narrow(0, 0, t)?.reshape((1, 1, t, hd))?;
        let sin = self.sin.narrow(0, 0, t)?.reshape((1, 1, t, hd))?;
        let mask = causal_mask(t, device)?;

        let mut x = self
            .tok_emb
            .index_select(&ids.flatten_all()?, 0)?
            .reshape((b, t, d))?;
        for block in &self.blocks {
            x = block.forward(&x, &cos, &sin, &mask, train)?;
        }
        let x = self.ln_f.forward(&x)?;
        let head = self.tok_emb.transpose(0, 1)?.contiguous()?;
        let logits = x.reshape((b * t, d))?.matmul(&head)?;
        logits.reshape((b, t, self.cfg.vocab_size))
    }
}
