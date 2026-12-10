//! `wor-model`: a from-scratch decoder-only GPT for Thai text, in pure Rust.
//!
//! Pipeline: `fetch` -> `tokenizer` -> `data` -> `model` -> `train` -> `checkpoint` -> `sample`.

pub mod calc;
pub mod checkpoint;
pub mod classifier;
pub mod config;
pub mod data;
pub mod eval;
pub mod fetch;
pub mod hybrid;
pub mod io_util;
pub mod model;
pub mod router;
pub mod sample;
pub mod synth;
pub mod tokenizer;
pub mod train;

pub use config::GptConfig;
pub use model::TinyGpt;
