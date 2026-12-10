# wor-model — TinyGPT from scratch, in Rust

A decoder-only GPT (RMSNorm + RoPE attention + SwiGLU, tied embeddings) that trains on a
character-level Thai corpus and samples text. No Python, no PyTorch, no pretrained weights.

## Why a tiny model

The target machine is an i7-4790K (4C/8T, AVX2) and a GTX 1060 3 GB (Pascal: no fast fp16,
no tensor cores, no CUDA toolkit installed). A competitive LLM cannot be trained here.
A ~1.5 M parameter model on a few million Thai characters is the honest first unit of progress;
it is also the base for distillation and a ternary (BitNet-style) follow-up.

## Quick start (from the repository root)

```powershell
# 1. Build a cleaned Thai corpus (~1k Wikipedia articles via the HF datasets-server)
cargo run --release -p wor-model --bin prepare_data -- --articles 1000

# 2. Train. Defaults: 4 layers, 4 heads, 128 dim, block 128, batch 16, 1500 steps.
cargo run --release -p wor-model --bin train

# 3. Sample
cargo run --release -p wor-model --bin generate -- --prompt "ประเทศไทย" --max-new 200
```

## Commands and flags

### prepare_data
| Flag | Default | Meaning |
|---|---|---|
| `--out` | `crates/model/data/corpus.txt` | cleaned corpus path (written atomically) |
| `--articles` | `1000` | articles to fetch |
| `--quiet` | off | suppress per-request progress |

### train
| Flag | Default | Meaning |
|---|---|---|
| `--data` | `crates/model/data/corpus.txt` | corpus |
| `--out` | `runs/tiny-th` | run directory (config, vocab, weights, meta) |
| `--steps` | `1500` | total optimizer steps including resumed steps |
| `--batch-size` | `16` | sequences per step |
| `--block-size` | `128` | context length |
| `--lr` | `0.003` | peak learning rate (warmup + cosine to 10%) |
| `--n-layer / --n-head / --n-embd` | `4 / 4 / 128` | architecture |
| `--dropout` | `0.0` | attention dropout |
| `--val-ratio` | `0.05` | validation split |
| `--seed` | `1337` | RNG seed |
| `--device` | `cpu` | `cpu` or `cuda` (requires `--features cuda`) |
| `--resume` | off | continue from `--out` (weights + optimizer state + step) |
| `--warmup` | `100` | warmup steps |
| `--eval-every` | `100` | validation interval |
| `--eval-batches` | `8` | validation batches per eval |
| `--log-every` | `20` | progress interval |
| `--save-every` | `250` | checkpoint interval |

Press `Ctrl+C` to finish the current step and save a checkpoint.

### generate
| Flag | Default | Meaning |
|---|---|---|
| `--model` | `runs/tiny-th` | run directory |
| `--prompt` | `ประเทศไทย` | prompt text |
| `--max-new` | `200` | new tokens |
| `--temperature` | `0.9` | `0` = greedy |
| `--top-k` | `40` | `0` = no top-k |
| `--top-p` | `0.95` | nucleus threshold |
| `--seed` | `42` | sampling seed |
| `--device` | `cpu` | `cpu` or `cuda` |

## What gets written

```
runs/tiny-th/
├── config.json            # GptConfig
├── vocab.json             # character alphabet (id 0 = <unk>)
├── model.safetensors      # weights
├── optimizer.safetensors  # AdamW moments (named by variable)
└── meta.json              # step, best_val, param_count, tokens_seen
```

## Phase 2: teach it a job (synthetic SFT + eval)

The fact table `crates/model/data/facts.tsv` (55 rows) and `sentences.tsv` (10 rows) are
rendered into Thai Q&A, word-order and sentence-structure tasks. The eval set uses a held-out
phrasing per fact, composed held-out sentences, and arithmetic outside the training range.

```powershell
# 1. Generate Q&A and the 70/30 mixed corpus (4.0M general + 1.5M SFT chars)
cargo run --release -p wor-model --bin build_sft

# 2. Baseline accuracy of the language-only checkpoint
cargo run --release -p wor-model --bin eval -- --model runs/tiny-th

# 3. Fine-tune from the base checkpoint (copy first so the base is not overwritten)
Copy-Item -Recurse runs/tiny-th runs/tiny-th-sft
cargo run --release -p wor-model --bin train -- --resume --out runs/tiny-th-sft \
  --data crates/model/data/mixed.txt --steps 2200 --lr 3e-4 --min-lr-ratio 1.0 \
  --warmup 0 --log-every 50 --eval-every 100 --save-every 200

# 4. Accuracy after SFT on the same eval file
cargo run --release -p wor-model --bin eval -- --model runs/tiny-th-sft
```

`eval` reports accuracy per category (`facts`, `structure`, `arithmetic`, `tool`).
`eval` defaults to greedy decoding (`--temperature 0`, `--top-k 1`) because the metric is
exact/containment match, not human preference. Use `--failures 20` to see misses.

## Calculator tool: memory vs code

Direct arithmetic asks the weights to memorize number facts. Decimal subtraction is outside what a
1.3M character-level model can represent, so the direct `arithmetic` score is expected to be low.
The tool path removes the math from the weights: the model only copies the expression into
`[[calc:...]]`, and the Rust evaluator computes the value.

```powershell
cargo run --release -p wor-model --bin calc -- "9.8 - 9.11"
# 0.69
```

SFT data includes prompts of the form `ใช้เครื่องคิดเลข: 9.8 - 9.11` whose answer is
`[[calc:9.8-9.11]]`. During eval, `wor_model::calc::resolve` evaluates the call and the result is
compared numerically (tolerance 1e-6) with the expected value. The `tool` category therefore
measures **copying + tool use**, while `arithmetic` measures **memorization**. The parser is a
hand-written recursive-descent evaluator: no `eval`, no shell, no network.

## Hybrid path: rules + facts + calculator (recommended here)

The 1.3M model is too small to hold facts reliably and too undertrained at 1,500 steps.
The production-shaped answer is deterministic and needs no weights:

```powershell
cargo run --release -p wor-model --bin ask -- --question "9.8 - 9.11 เท่ากับเท่าไร"
# 0.69

cargo run --release -p wor-model --bin ask -- --question "กรุงเทพฯอยู่ภาคไหน"
# กลาง

cargo run --release -p wor-model --bin eval_hybrid
# hybrid accuracy 155/155 (100.0%)
```

Three layers: arithmetic goes to `calc`, sentence structure to the SVO lexicon from
`sentences.tsv`, and facts to `facts.tsv` in both directions
(`เชียงใหม่ -> เหนือ` and `โตเกียว -> ประเทศญี่ปุ่น`). Unknown questions return nothing instead of a
fabricated answer. On a fresh 10-item paraphrase set that was **not** used to write rules, the
hybrid scores 5/10 (50%): rules are exact but brittle. The model is the intended fallback for
unseen phrasing, once it is trained enough to be useful.

## Train the method, not the answer

The router can expose its decision before executing it:

```powershell
cargo run --release -p wor-model --bin ask -- --question "โตเกียวเป็นเมืองหลวงประเทศอะไร" --plan
# {
#   "tool": "lookup",
#   "relation": "capital",
#   "query": "โตเกียว",
#   "reverse": true
# }
```

The tiny model should be trained on **this plan**, not on the final answer. The executor
(`facts.tsv` + `calc`) produces the answer, so a correct plan gives a correct answer by
construction. What the student must learn is small: intent (calc / lookup / structure / unknown),
slots (relation, query, direction), and refusal when no rule applies. The hard work is
**paraphrase coverage** — synonyms, word order, politeness, typos — because that is where the
plan changes. Watch **plan accuracy**; answer accuracy follows.

## Curriculum: what to teach the router, in order

If I were teaching this system, I would teach **seven skills**, easiest first. The student never
sees a fact or an answer; it only sees question -> plan.

| # | Skill | Example target | Why it comes here |
|---|---|---|---|
| 1 | Output format | `ถาม: ...\nแผน: lookup\|capital\|โตเกียว\|rev` | the model must first learn where to write |
| 2 | Intent | `calc` vs `lookup` vs `structure` vs `unknown` | one of four choices, not free text |
| 3 | Slot copy | `query=โตเกียว`, `subject=เด็ก` | copy spans from the question |
| 4 | Direction | `rev` for city -> country, `fwd` otherwise | lookup has two directions |
| 5 | Refusal | `unknown` for weather, opinions, chit-chat | never fabricate |
| 6 | Paraphrase | polite prefix/suffix, synonyms, aliases | the real generalization test |
| 7 | Multi-step | `lookup currency -> lookup capital` | only after 1-6 are stable |

How the data is built:

```powershell
# teacher = the deterministic hybrid; it labels every question with a plan
cargo run --release -p wor-model --bin build_router
# train=13345 eval=215 | held-out styles: synonym + alias
cargo run --release -p wor-model --bin train -- --resume --out runs/router \
  --data crates/model/data/router_mixed.txt --steps 6000 --lr 1e-3 \
  --min-lr-ratio 1.0 --warmup 0
# exact plan, intent, and executed-answer accuracy
cargo run --release -p wor-model --bin eval_router -- --model runs/router
```

Training styles 1-2 (prefix/suffix) and holding out styles 3-4 (synonym/alias) is deliberate:
the eval measures whether the student can follow a **method** it has not seen phrased that way,
not whether it memorized the training strings.

What I would improve next, in order: mask the loss to plan tokens only (so the model does not
spend capacity generating the question), add typo/noise augmentation, then add multi-step plans.
If exact-plan accuracy plateaus, the same data can train a 0.5B model instead.

## Router experiment: generation vs classification

The same teacher-labelled data was used for two students.

| Student | Plan accuracy | Notes |
|---|---|---|
| TinyGPT, 1.28M, 3,000 steps | **0/215 (0%)** | output fragments (`calc`, digits), cannot hold the format |
| Intent classifier, 4,096 char n-grams | **214/215 (99.5%)** | 9/10 on a fresh probe written after training |
| Rules + facts + calc | 100% templates / 50% fresh paraphrase | exact but brittle |

The lesson: **choosing the method is a classification problem, not free-form generation.** A
small logistic-regression model over character n-grams learns it from 13k teacher labels in under
a second, while the 1.28M generative model cannot. Match the model class to the sub-task:
intent -> classifier, slots -> extraction/rules, facts -> lookup, arithmetic -> calculator, and
only open-ended language -> an LLM.

```powershell
cargo run --release -p wor-model --bin train_router_clf
cargo run --release -p wor-model --bin eval_router_clf
```

## End-to-end: rules first, classifier as fallback

`ask` and `eval_hybrid` accept `--classifier runs/router_clf.json`. The order is:

1. deterministic `plan()` (rules + facts + calc)
2. if the plan is `unknown`, ask the intent classifier
3. re-extract slots with `plan_with_intent`
4. execute; never fabricate when slots are missing

```powershell
cargo run --release -p wor-model --bin ask -- --classifier runs/router_clf.json \
  --question "ห้าบวกห้าเท่ากับเท่าไร"
# 10
cargo run --release -p wor-model --bin eval_hybrid -- --classifier runs/router_clf.json
```

| Eval set | Accuracy | Fallbacks |
|---|---|---|
| 155 template items | 155/155 | 0 |
| 10 tuned paraphrases | 10/10 | 0 |
| 10 earlier paraphrases | 10/10 | 1 rescued |
| 10 fresh paraphrases (written before the run) | 10/10 | 1 rescued |

The classifier only rescues what the rules cannot parse, so it adds coverage without slowing the
common path. Ten fresh items is a smoke test, not broad proof; the next honest step is a larger
held-out set.

## Personal notes (external memory)

Notes are a separate append-only JSONL file; weights never change.

```powershell
# remember / supersede
cargo run --release -p wor-model --bin ask -- --user wor --question "จำไว้ว่า drink = กาแฟดำ"
cargo run --release -p wor-model --bin ask -- --user wor --question "จำอะไรเกี่ยวกับ drink"
# drink = กาแฟดำ

# newest value wins
cargo run --release -p wor-model --bin ask -- --user wor --question "จำไว้ว่า drink = ชาเขียว"
cargo run --release -p wor-model --bin ask -- --user wor --question "จำอะไรเกี่ยวกับ drink"
# drink = ชาเขียว

# forget writes a tombstone, history stays on disk
cargo run --release -p wor-model --bin ask -- --user wor --question "ลืม drink"
```

The default file is `runs/notes.jsonl`; `--user` is the namespace. Syntax is explicit
(`key = value`) for now; extracting a key from free-form "จำไว้ว่าฉันชอบกาแฟดำ" is the next
natural-language step. `NoteStore` keeps tombstones so a delete is auditable.

## Domain crates (planned, not faked)

`crates/calc` (olympiad math, computer engineering) and `crates/astro` (bazi, vedic, western,
human design) exist as placeholders. They should plug into the router as tools, but no chart or
solver will ship until it is a real implementation. The shared astro core is an ephemeris + solar
terms; every system (bazi, vedic, western, human design) depends on it. Calc starts with verifiable
pieces (bigint, modular arithmetic, combinatorics, number bases, Boolean logic).

## Tests

```powershell
cargo test -p wor-model
```

Covers vocab round-trip, corpus splits/windows, causal-mask invariance, forward shapes,
AdamW loss reduction, checkpoint round-trip, deterministic sampling, and wiki-text cleaning.

## CUDA

```powershell
cargo run --release -p wor-model --features cuda --bin train -- --device cuda
```

CUDA is compile-gated: without the feature, `--device cuda` returns an actionable error.
On Pascal, fp32 is the only sensible dtype; fp16 math is 1:64 on this GPU.

## Known limits

- Character-level tokenization (one id per Thai character). A BPE tokenizer is the next step.
- 1–5 M parameters; expect locally coherent phrases, not general knowledge.
- The corpus fetch depends on `datasets-server.huggingface.co` and rate limits.
