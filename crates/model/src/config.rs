use anyhow::{Result, bail};
use serde::{Deserialize, Serialize};

/// Architecture of the decoder-only transformer.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct GptConfig {
    pub vocab_size: usize,
    pub n_layer: usize,
    pub n_head: usize,
    pub n_embd: usize,
    pub block_size: usize,
    #[serde(default)]
    pub dropout: f64,
}

impl GptConfig {
    /// A ~1.5M parameter configuration that fits the CPU/GPU budget of this machine.
    pub fn tiny(vocab_size: usize) -> Self {
        Self {
            vocab_size,
            n_layer: 4,
            n_head: 4,
            n_embd: 128,
            block_size: 128,
            dropout: 0.0,
        }
    }

    pub fn validate(&self) -> Result<()> {
        if self.vocab_size < 2 {
            bail!("vocab_size must be >= 2, got {}", self.vocab_size);
        }
        if self.n_layer == 0 || self.n_head == 0 || self.n_embd == 0 || self.block_size == 0 {
            bail!("n_layer, n_head, n_embd and block_size must all be > 0");
        }
        if self.n_embd % self.n_head != 0 {
            bail!(
                "n_embd ({}) must be divisible by n_head ({})",
                self.n_embd,
                self.n_head
            );
        }
        if (self.n_embd / self.n_head) % 2 != 0 {
            bail!(
                "head dimension ({}) must be even for RoPE",
                self.n_embd / self.n_head
            );
        }
        if !(0.0..1.0).contains(&self.dropout) {
            bail!("dropout must be in [0, 1), got {}", self.dropout);
        }
        Ok(())
    }

    /// Parameter count for the tied-weight model (embedding + blocks + final norm).
    pub fn param_count(&self) -> usize {
        let d = self.n_embd;
        let block = 16 * d * d + 2 * d;
        self.vocab_size * d + self.n_layer * block + d
    }

    pub fn save(&self, path: &std::path::Path) -> Result<()> {
        let json = serde_json::to_vec_pretty(self)?;
        crate::io_util::atomic_write(path, &json)
    }

    pub fn load(path: &std::path::Path) -> Result<Self> {
        let raw = std::fs::read(path)?;
        let cfg: Self = serde_json::from_slice(&raw)?;
        cfg.validate()?;
        Ok(cfg)
    }
}
