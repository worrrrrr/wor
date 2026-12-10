# Product & Architecture Specification

## 1. Executive Summary & Slop Cleanup Targets

**End state.** `crates/model` (package `wor-model`) is a Rust-only, from-scratch decoder-only GPT (TinyGPT) that can (a) download and clean a Thai text corpus, (b) build a character-level vocabulary and tokenize the corpus, (c) train a configurable transformer on CPU (CUDA optional), (d) resume from checkpoints, (e) report train/validation loss and perplexity, and (f) generate Thai text from a prompt with temperature / top-k / top-p sampling. No Python, no external model files, no API calls at training time.

**Why this shape.** The machine is an i7-4790K (4C/8T, AVX2) with 16 GB RAM and a GTX 1060 3 GB (Pascal, no fast fp16, no tensor cores, no CUDA toolkit installed). A large LLM cannot be trained here; a 1–5 M parameter model trained on a few million Thai characters is the honest, verifiable unit of progress, and it doubles as the foundation for distillation and a ternary (BitNet-style) follow-up.

**Slop cleanup targets from `scan-workspace-slop.mjs`:** the scan reported 0 source files and 0 findings for this workspace. Separately, the workspace contains eight near-identical stub crates (each `lib.rs` is the same `add(a,b)` demo) and `crates/agent`, `crates/astro`, `crates/calc` are present on disk but are not workspace members. This change does not reuse the stub pattern: `wor-model` ships only real modules, and no placeholder `add()` boilerplate.

## 2. Canonical Screen Zone Allocation (headless adaptation: artifact zones)

This deliverable is a headless CLI/ML crate; it has no browser UI. Every artifact has exactly one home.

| Artifact / control | Canonical home | Duplicate locations removed |
|---|---|---|
| Raw corpus | `crates/model/data/corpus.txt` (gitignored) | none |
| Vocabulary | `<run_dir>/vocab.json` | none |
| Model config | `<run_dir>/config.json` | none |
| Weights | `<run_dir>/model.safetensors` | none |
| Latest checkpoint | `<run_dir>/checkpoint.safetensors` + `checkpoint.meta.json` | none |
| Metrics / loss history | `<run_dir>/metrics.jsonl` | none |
| Training log | `<run_dir>/train.log` (tee of stdout) | none |
| CLI entry points | `src/bin/train.rs`, `src/bin/generate.rs`, `src/bin/prepare_data.rs` | none |
| Shared logic | `src/lib.rs` modules (`tokenizer`, `data`, `config`, `model`, `train`, `sample`, `checkpoint`) | none |

## 3. Proactive UX & Zero-Blank-Slate Contract

- **Zero args.** Running any binary with no arguments prints usage, one copy-pasteable example, and exits 0. It never panics and never writes files.
- **prepare_data.** `prepare_data --out data/corpus.txt --articles 1000` fetches Thai Wikipedia rows from the public Hugging Face datasets-server, strips markup/control characters, normalizes whitespace, de-duplicates paragraphs, prints `articles=N chars=M`, and writes the corpus atomically (temp file + rename). A network/HTTP error prints the status and the URL and exits non-zero without leaving a partial corpus.
- **train.** Prints a startup banner (device, parameter count, vocab size, tokens, steps). Every `--log-every` steps prints `step k/N | loss X | val Y | lr Z | tok/s W | elapsed`. On `Ctrl+C` it finishes the current step, saves a checkpoint, prints `saved <path>`, and exits 0 if the step completed.
- **generate.** Prints the prompt, then the continuation, then a one-line summary (tokens generated, tokens/s). End-of-text or `--max-new` ends generation cleanly.
- **Resume.** `train --resume <run_dir>` loads config + checkpoint and continues from `global_step`, preserving the optimizer state when present.

## 4. Interactive DOM & data-testid Contract

**Not applicable: this crate has no DOM and no browser surface.** The required WStack UI contract tokens are explicitly reserved, not faked: `starter-card`, `combobox-menu`, `composer-chip`, `ghost-text-hint`, `followup-chip`, `workspace-drawer`. Likewise the reserved keyboard rules for a future web surface — `Backspace` removing the last composer chip, `Tab` accepting ghost text when the combobox is closed — are **not implemented here** because no composer exists. The CLI keyboard contract is limited to `Ctrl+C` (graceful checkpoint + exit) and `Ctrl+D`/EOF (clean exit in generate).

## 5. Real Tool, Multimodal & Panel Execution Architecture (headless adaptation: pipeline execution)

- **Pipeline stages.** `prepare_data` -> `tokenizer::Vocab` -> `data::Corpus` (train/val split, random windows) -> `model::TinyGpt` -> `train::fit` -> `checkpoint` -> `sample::generate`.
- **Tokenizer.** Character-level, built from the corpus plus a reserved `<unk>` id 0; deterministic sorted vocabulary; `encode`/`decode` round-trip; unknown characters map to id 0 and are reported, never silently dropped.
- **Model.** Decoder-only transformer: token embedding, learned or rotary positional encoding (RoPE), pre-norm RMSNorm, causal multi-head self-attention, SwiGLU MLP, weight-tied output head. Fully masked: position `t` cannot attend to `> t`.
- **Training.** AdamW, warmup + cosine decay, gradient clipping, dropout (configurable), cross-entropy loss, validation every `--eval-every` steps, best-checkpoint tracking by validation loss.
- **Device.** `--device cpu|cuda`; `cpu` is the default and the only required path. CUDA is a compile-time feature and is never assumed present.
- **No agent layer.** This headless crate intentionally ships no `builtin` agent tools, no `script` sandbox execution, no `mcp` client, and no `multimodal`/`image/png` content parts. Those capabilities belong to the existing `plugin`, `sandbox`, `client` crates. There is no agent loop, so `maxSteps`/`stepCountIs` do not apply and are not pretended.

## 6. Failure Handling & State Preservation

- Missing corpus -> actionable error naming `prepare_data`.
- Corpus shorter than `block_size + 1` -> error listing actual and required character counts.
- Unknown characters -> mapped to `<unk>`, counted, and summarized at the end of tokenization.
- Corrupt/incompatible checkpoint -> error naming the file and expected config fields; the previous checkpoint is never overwritten by a failed load.
- NaN/Inf loss -> stop immediately, print the step and last finite loss, save the last good checkpoint path, exit non-zero.
- Out-of-memory / CUDA unavailable -> explicit message; CPU fallback only with `--device cpu`, never silent.
- Atomic writes for corpus, vocab, config, weights, and metrics; a crashed run leaves the previous files intact.

## 7. Automated Verification Matrix

- `cargo test -p wor-model` — tokenizer round-trip, unknown-char mapping, config (de)serialization, causal-mask invariance (changing a future token does not change earlier logits), forward-pass shapes, sampling shape/length, checkpoint save/load equality, training loss decreases on an overfit batch.
- `cargo run -p wor-model --bin prepare_data -- --help` and a real fetch of >= 100 articles.
- `cargo run --release -p wor-model --bin train -- --steps 200 ...` produces `config.json`, `vocab.json`, `model.safetensors`, `metrics.jsonl`.
- `cargo run --release -p wor-model --bin generate -- --model <run_dir> --prompt "..."` prints non-empty Thai text.
- Evidence: saved stdout, `metrics.jsonl`, parameter count, final train/val loss, and a generation transcript.

## 8. Requirements Traceability

| ID | Verbatim user requirement | Implementation area | Verification |
|---|---|---|---|
| R1 | "เทรนโมเดลใหญ่ไม่ได้ มันมีวิธีไหนบ้าง วิธีที่ไม่เหมือนแบบเดิมๆ" | tiny-from-scratch GPT + distillation-ready artifacts | end-to-end training run on this machine |
| R2 | "crates/model?" | `crates/model` package `wor-model` added to workspace | `cargo metadata` lists it |
| R3 | "ระยะ 1: Tiny GPT ให้รันได้" | `train` binary trains and checkpoints | `cargo run ... train` log + `metrics.jsonl` |
| R4 | "สร้าง ai llm ด้วย rust" | Rust-only model, tokenizer, trainer, sampler | `cargo test` + no Python imports/scripts |
| R5 | Thai text generation | Thai Wikipedia corpus + char vocab + generate binary | generated Thai transcript |
| R6 | Must run on GTX 1060 3GB / i7-4790K | CPU default, CUDA optional, 1–5M params | training completes on CPU in documented time |
| R7 | Measurable proof, not claims | train/val loss, perplexity, tokens/s, metrics.jsonl | EVIDENCE.md table |
| R8 | Resumable long runs | checkpoint + optimizer state + `--resume` | stop/resume test in unit tests |

## 9. Phase 2 — Synthetic Data, SFT and Measured Learning

The user asked whether data can be created so the model actually learns. Phase 2 answers with a closed loop: a verifiable fact table, template-generated Thai Q&A, a held-out eval set, supervised fine-tuning of the Phase 1 weights, and a before/after accuracy table. No API teacher is required; every generated pair is deterministic from checked-in facts.

**Synthetic data contract.** `crates/model/data/facts.tsv` is a tab-separated `subject<TAB>relation<TAB>object` table limited to facts that can be verified by inspection (province regions, capitals, currencies, languages, province counts, animal sounds, colors). `synth::train_pairs` renders each fact through three training phrasings; `synth::eval_items` renders a fourth, held-out phrasing plus held-out arithmetic pairs. Arithmetic is generated deterministically with a seeded RNG. The same seed and facts always produce byte-identical output.

**SFT corpus contract.** `build_sft` writes a mixed corpus: 70% general Thai text from the Phase 1 corpus + 30% Q&A rendered as `ถาม: ...\nตอบ: ...\n\n`, and a JSONL eval file. The SFT run starts from the Phase 1 checkpoint with a constant low learning rate (`--min-lr-ratio 1.0`) so the base run is never overwritten.

**Eval contract.** Each item is `{question, answers[], exact}`. Generation prompts `ถาม: {q}\nตอบ: ` and stops at the first newline or `--max-new`. Text answers match by normalized containment; numeric answers match exactly. The report prints total, correct, accuracy, and the first ten failures verbatim. "Learning" is only claimed when the SFT checkpoint beats the base checkpoint on the same eval file and seed.

## 10. Requirements Traceability (Phase 2)

| ID | Verbatim user requirement | Implementation area | Verification |
|---|---|---|---|
| R9 | "สร้าง ข้อมูล เพื่อให้เกิดการเรียนรู้ได้ไหม" | `synth` + `data/facts.tsv` | deterministic unit test + generated pair counts |
| R10 | "สอนมันไม่ได้หรอ" | SFT resume run on mixed corpus | eval before vs after |
| R11 | Needs proof of learning | `eval` binary + JSONL report | accuracy numbers on held-out eval |
| R12 | Must not forget Thai | 70/30 general/SFT mix | general-corpus sample + val loss check |

## 11. Phase 3 — Hybrid Answer Path (rules + facts + calculator)

**Decision.** On this hardware the correctness layer is deterministic, not parametric. `Knowledge::answer` routes in order: Thai/symbolic arithmetic -> `calc::eval`; sentence structure -> SVO lexicons built from `sentences.tsv`; facts -> longest-subject match plus a relation keyword over `facts.tsv`. Unmatched questions return `None`; the router never fabricates.

**Measured comparison (same 155-item eval).** Base TinyGPT 0/155; SFT TinyGPT 0/155 (undertrained: 0.44 epochs base, 0.6 epochs SFT); hybrid 155/155 (facts 55/55, structure 20/20, arithmetic 40/40, tool 40/40). A 10-item paraphrase set written after the rules scores 10/10 (regression). A fresh 10-item paraphrase set written independently scores 5/10 (generalization): rules cover known phrasings, not arbitrary language.

**Contract.** `ask` answers one question, `eval_hybrid` reports per-category accuracy on the same JSONL as the model eval, and aliases (`กรุงเทพฯ`, `กทม`, `สุนัข`, country names without `ประเทศ`) are expanded once before routing. Thai number words, reverse lookups and free word order are explicitly not claimed.

## 12. Requirements Traceability (Phase 3)

| ID | Verbatim user requirement | Implementation area | Verification |
|---|---|---|---|
| R18 | "คอมมันกาก หาวิธีอื่นดีกว่าให้มันจำ" | `hybrid` router + `ask` | 155/155 on the shared eval |
| R19 | "ต้องเทียบให้เห็นว่าวิธีไหนได้ผลกว่า" | `eval_hybrid` vs `eval` | same 155 items, category table |
| R20 | "ข้อจำกัดของ rule-based คืออะไร" | paraphrase probes | 10/10 tuned, 5/10 fresh held-out |

## 13. Phase 4 — The Plan Is the Training Target

The router exposes `Plan { Calc { expression }, Lookup { relation, query, reverse }, Structure { subject, verb, object, mode }, Unknown }` and `execute(plan)` resolves it against `facts.tsv` and `calc`. `ask --plan` prints the plan JSON without executing it. The intended student objective is question -> plan (intent + slots + direction + refusal), not question -> answer. Plan accuracy is the primary metric; answer accuracy is a consequence of executing a correct plan. Paraphrase coverage is the dataset bottleneck and is explicitly measured with fresh held-out probes rather than the tuned regression set.

## 14. Phase 5 — Router Curriculum and Held-Out Paraphrase Split

The student target is the compact plan string (`calc|EXPR`, `lookup|REL|QUERY|fwd|rev`, `structure|MODE|S|V|O`, `unknown`). The teacher is the deterministic hybrid. Training uses base questions plus polite prefix/suffix paraphrases; evaluation uses synonym and alias styles that never appear in training, plus fresh unknown questions. Metrics are reported in three tiers: exact plan match, intent match, and executed-answer match. A correct plan implies a correct answer by construction because the executor owns the facts and the calculator. The curriculum order is format -> intent -> slots -> direction -> refusal -> paraphrase -> multi-step.

## 15. Phase 6 — Router Student: Classification Beats Generation

The generative student (TinyGPT 1.28M, 3,000 further steps) scored 0/215 exact plans. The classification student (4,096-dim char 1-3 gram hashing, multinomial logistic regression, sparse AdaGrad, 13,345 teacher labels) scored 214/215 (99.5%) and 9/10 on a fresh probe. Conclusion: intent routing is a classification problem; a ~100 KB model (16,384 weights) is the correct tool. Slots remain extraction/rules, facts remain in `facts.tsv`, arithmetic remains in `calc`. The generative model is retained for open-ended language only.

## 16. Phase 7 — Classifier Fallback in the Answer Path

`ask` and `eval_hybrid` run rules first. Only when `plan()` returns `Unknown` do they consult the intent classifier (confidence >= 0.4) and call `plan_with_intent`, which normalizes Thai number words and retries calc/lookup/structure slot extraction. Measured on CPU: 155/155 templates (0 fallbacks), 10/10 tuned paraphrases (0), 10/10 earlier held-out (1 rescued), 10/10 fresh paraphrases written before the run (1 rescued). The rescue was Thai word arithmetic. Ten fresh items is a smoke test, not a generalization benchmark.

## 17. Phase 8 — External Personal Notebook

`NoteStore` is an append-only JSONL store with `{ts,user,key,value,source,deleted}`. `remember` appends; `forget` appends a tombstone; `recall` returns the newest non-deleted value for an exact normalized key; `search` returns the newest value per key filtered by a substring. `ask` handles explicit commands `จำไว้ว่า key = value`, `ลืม key`, and `จำอะไรเกี่ยวกับ query` before touching the router. Namespaces are per `--user`. Natural-language key extraction is explicitly a later step; the current syntax is deterministic and tested. `crates/calc` and `crates/astro` remain placeholders until real solvers/ephemeris logic exists; no fake domains are wired.

## 18. Phase 9 — calc Domain (exact olympiad math)

`crates/calc` is a workspace member with exact `BigRational` evaluation (`eval_exact`: + - * / ^, parentheses, decimals, fractions), combinatorics (factorial, binomial, permutations, Catalan, fast Fibonacci), modular arithmetic (`pow_mod`, `mod_inverse`, `crt`), number theory (deterministic 64-bit Miller-Rabin, Pollard rho factorization, divisors, sieve) and base 2-36 conversion. A `calcx` CLI exposes every function. 5 tests pass; workspace tests pass. Limits are explicit: exponent cap 10,000, 64-bit factorization, no symbolic algebra. `crates/astro` remains a placeholder until a real ephemeris/solar-term core exists.

## 19. Phase 10 — Exact Math, Computer Engineering, Astro Core

`Plan::Exact` routes fraction/exponent questions to `calc::rational::eval_exact` (BigRational) while the everyday float path stays unchanged. Examples: `1/3+1/6 -> 1/2`, `0.1+0.2 -> 3/10`, `2^100` exact. `crates/calc` gains a computer-engineering module (two's complement, hex, Amdahl, CPI, MIPS, size units) exposed through `calcx`. `crates/astro` ships only ephemeris-free calculations: western sun sign from a date and Chinese year animal; BaZi, natal charts, vedic and human design are explicitly not implemented because they require planetary positions. Workspace tests: 52 passing.

## 20. Phase 11 — Personal AI Agentic MVP

`wor-core` defines the `Tool` contract; `wor-knowledge` owns facts and the append-only notebook; `wor-plugin` registers calc/astro/facts/notes (and opt-in shell); `wor-agent` runs the loop (explicit commands -> notes -> router -> classifier -> API brain), keeps a 10-turn history, writes a JSONL transcript, and supports a TUI. `wor-client` provides an OpenAI-compatible client with an explicit `TOOL <name> <args>` loop (max 4 steps). `wor-sandbox` provides timeout/output-cap/cwd-jail command execution and is explicitly not an OS container. Measured: plugin 4 tests, sandbox 3, client 2, agent 5, golden eval 22/22. Natal charts and native provider tool-call APIs remain unimplemented rather than faked.
