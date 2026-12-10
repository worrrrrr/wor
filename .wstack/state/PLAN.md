# Plan: wor-model TinyGPT (crates/model)

## Goal
After this change the workspace can train a decoder-only Thai GPT from scratch with Rust only, resume it, and generate text on the i7-4790K CPU or the GTX 1060 when a CUDA toolkit exists.

## Baseline
- Branch / commit: master @ 6f47583
- Existing tests: `cargo test` -> 4 placeholder tests in stub crates
- Dev server: not applicable (headless CLI crate)
- Known failures: none recorded

## Invariants (must remain true)
1. No Python, shell script, or external model file is required.
2. Position t never attends to position > t.
3. CPU is the default device; the full pipeline runs without CUDA.
4. Checkpoint writes are atomic; a failed load never corrupts an existing checkpoint.
5. No DOM/UI contract is faked in this headless crate.

## Behavior Contracts
- B1: Given Thai text, Vocab::build/encode/decode round-trips it and unseen chars map to id 0.
- B2: Given token ids, Corpus splits train/val and samples in-bounds (x, y) windows.
- B3: Given a token batch, TinyGpt returns (B,T,V) logits and future tokens cannot change prefix logits.
- B4: Given a fixed batch, repeated AdamW steps lower loss; save/load preserves logits.
- B5: Given a checkpoint, generate returns prompt + continuation and stops at max_new_tokens.
- B6: Given HTTP access, prepare_data writes a cleaned corpus; train/generate run headless and log progress.

## data-testid Contract
None: headless crate, no DOM. Top-level `testIds` is empty by design.

## Tasks
| # | Kind | Task | Files | Verify | Est |
|---|---|---|---|---|---|
| T01 | test | RED: character vocab round-trip with unknown mapping | crates/model/tests/tokenizer.rs | `cargo test -p wor-model --test tokenizer` | 5m |
| T02 | implement | Implement deterministic character vocab with JSON persistence | crates/model/src/tokenizer.rs<br>crates/model/src/lib.rs<br>crates/model/Cargo.toml | `cargo test -p wor-model --test tokenizer` | 12m |
| T03 | test | RED: corpus split with in-bounds window sampling | crates/model/tests/data.rs | `cargo test -p wor-model --test data` | 6m |
| T04 | implement | Implement tokenized corpus with train/val windows | crates/model/src/data.rs<br>crates/model/src/lib.rs | `cargo test -p wor-model --test data` | 10m |
| T05 | test | RED: causal mask hides future tokens | crates/model/tests/model.rs | `cargo test -p wor-model --test model` | 8m |
| T06 | implement | Implement GPT config serialization with validation | crates/model/src/config.rs<br>crates/model/src/lib.rs | `cargo test -p wor-model --test model` | 8m |
| T07 | implement | Implement TinyGPT transformer forward pass | crates/model/src/model.rs | `cargo test -p wor-model --test model` | 18m |
| T08 | test | RED: one training step lowers loss on fixed batch | crates/model/tests/train.rs | `cargo test -p wor-model --test train` | 10m |
| T09 | implement | Implement AdamW trainer with cosine schedule + clipping | crates/model/src/train.rs<br>crates/model/src/lib.rs | `cargo test -p wor-model --test train` | 18m |
| T10 | implement | Implement atomic checkpoint save/load | crates/model/src/checkpoint.rs<br>crates/model/src/lib.rs | `cargo test -p wor-model --test train` | 12m |
| T11 | test | RED: sampler respects length + seed | crates/model/tests/sample.rs | `cargo test -p wor-model --test sample` | 6m |
| T12 | implement | Implement temperature, top-k, top-p sampling | crates/model/src/sample.rs<br>crates/model/src/lib.rs | `cargo test -p wor-model --test sample` | 14m |
| T13 | test | RED: corpus cleaner strips markup + bad chars | crates/model/tests/prepare.rs | `cargo test -p wor-model --test prepare` | 6m |
| T14 | implement | Implement Wikipedia fetch + text cleaning | crates/model/src/fetch.rs<br>crates/model/src/lib.rs<br>crates/model/src/bin/prepare_data.rs | `cargo test -p wor-model --test prepare` | 15m |
| T15 | implement | Implement train binary with resume + metrics | crates/model/src/bin/train.rs<br>crates/model/src/lib.rs | `cargo run --release -p wor-model --bin train -- --help` | 18m |
| T16 | implement | Implement generate binary for prompt continuation | crates/model/src/bin/generate.rs | `cargo run --release -p wor-model --bin generate -- --help` | 10m |
| T17 | docs | Document run commands + measured baselines | crates/model/README.md | `cargo run -p wor-model --bin train -- --help` | 8m |

## Execution Log
| Task | Status | Evidence |
|---|---|---|
| T01 | pending | |

## Risks / Unknowns
- No CUDA toolkit installed; CUDA feature is compile-gated and unverified on this machine.
- CPU training throughput is unknown until the first benchmark; corpus size is chosen from that.
- HF datasets-server rate limits during prepare_data.

## Revisions
- Rev 1 (initial lock): 17 tasks, 6 behaviors.
