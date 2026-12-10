use anyhow::{Result, bail};
use candle_core::{Device, Tensor};
use rand::Rng;

pub struct Corpus {
    train: Vec<u32>,
    val: Vec<u32>,
}

impl Corpus {
    pub fn from_ids(mut ids: Vec<u32>, val_ratio: f64) -> Self {
        let n = ids.len();
        let mut val_len = ((n as f64) * val_ratio).round() as usize;
        val_len = val_len.min(n.saturating_sub(1));
        let split = n - val_len;
        let val = ids.split_off(split);
        Self { train: ids, val }
    }

    pub fn from_text(vocab: &crate::tokenizer::Vocab, text: &str, val_ratio: f64) -> (Self, usize) {
        let (ids, unknown) = vocab.encode(text);
        (Self::from_ids(ids, val_ratio), unknown)
    }

    pub fn train_len(&self) -> usize {
        self.train.len()
    }

    pub fn val_len(&self) -> usize {
        self.val.len()
    }

    pub fn train_ids(&self) -> &[u32] {
        &self.train
    }

    pub fn val_ids(&self) -> &[u32] {
        &self.val
    }

    pub fn batch(
        &self,
        train: bool,
        batch_size: usize,
        block_size: usize,
        rng: &mut impl Rng,
    ) -> Result<(Tensor, Tensor)> {
        self.batch_on(train, batch_size, block_size, rng, &Device::Cpu)
    }

    pub fn batch_on(
        &self,
        train: bool,
        batch_size: usize,
        block_size: usize,
        rng: &mut impl Rng,
        device: &Device,
    ) -> Result<(Tensor, Tensor)> {
        let data = if train { &self.train } else { &self.val };
        if data.len() < block_size + 1 {
            bail!(
                "corpus split has {} tokens but block_size+1 = {} is required",
                data.len(),
                block_size + 1
            );
        }
        if batch_size == 0 || block_size == 0 {
            bail!("batch_size and block_size must be > 0");
        }
        let mut xs = Vec::with_capacity(batch_size * block_size);
        let mut ys = Vec::with_capacity(batch_size * block_size);
        let max_start = data.len() - block_size - 1;
        for _ in 0..batch_size {
            let start = rng.gen_range(0..=max_start);
            xs.extend_from_slice(&data[start..start + block_size]);
            ys.extend_from_slice(&data[start + 1..start + block_size + 1]);
        }
        let x = Tensor::from_vec(xs, (batch_size, block_size), device)?;
        let y = Tensor::from_vec(ys, (batch_size, block_size), device)?;
        Ok((x, y))
    }
}
