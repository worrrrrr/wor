use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use candle_core::Tensor;
use candle_nn::VarMap;
use serde::{Deserialize, Serialize};

use crate::train::AdamW;

pub const WEIGHTS_FILE: &str = "model.safetensors";
pub const OPTIMIZER_FILE: &str = "optimizer.safetensors";
pub const META_FILE: &str = "meta.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CheckpointMeta {
    pub step: usize,
    pub best_val: Option<f64>,
    pub param_count: usize,
    pub tokens_seen: u64,
}

fn rename_into(tmp: PathBuf, dest: &Path) -> Result<()> {
    std::fs::rename(&tmp, dest)
        .with_context(|| format!("failed to move {} to {}", tmp.display(), dest.display()))
}

pub fn save(dir: &Path, varmap: &VarMap, opt: Option<&AdamW>, meta: &CheckpointMeta) -> Result<()> {
    std::fs::create_dir_all(dir)?;

    let weights_tmp = dir.join(format!(".{WEIGHTS_FILE}.tmp"));
    varmap.save(&weights_tmp)?;
    rename_into(weights_tmp, &dir.join(WEIGHTS_FILE))?;

    if let Some(opt) = opt {
        let opt_tmp = dir.join(format!(".{OPTIMIZER_FILE}.tmp"));
        let state = opt.state();
        candle_core::safetensors::save(&state, &opt_tmp)?;
        rename_into(opt_tmp, &dir.join(OPTIMIZER_FILE))?;
    }

    let meta_json = serde_json::to_vec_pretty(meta)?;
    crate::io_util::atomic_write(&dir.join(META_FILE), &meta_json)?;
    Ok(())
}

pub fn load(dir: &Path, varmap: &mut VarMap, opt: Option<&mut AdamW>) -> Result<CheckpointMeta> {
    let meta_raw = std::fs::read(dir.join(META_FILE))
        .with_context(|| format!("no checkpoint in {}; run train first", dir.display()))?;
    let meta: CheckpointMeta = serde_json::from_slice(&meta_raw)?;

    varmap.load(dir.join(WEIGHTS_FILE))?;

    if let Some(opt) = opt {
        let path = dir.join(OPTIMIZER_FILE);
        if path.exists() {
            let dev = opt.device().clone();
            let state: HashMap<String, Tensor> = candle_core::safetensors::load(&path, &dev)?;
            opt.load_state(&state)?;
        }
    }
    Ok(meta)
}
