# Evidence — wor-model (TinyGPT + synthetic SFT + hybrid)

Date: 2026-12-11
Machine: Intel i7-4790K (4C/8T), 16 GB RAM, GTX 1060 3 GB (no CUDA toolkit)
Rust: 1.100.1, edition 2024, candle 0.11.1, CPU backend

## 1. Corpus

```
cargo run --release -p wor-model --bin prepare_data -- --articles 1000
articles=1000 chars=7385506 requests=11 -> crates/model/data/corpus.txt
```

## 2. Base language training (1500 steps)

```
cargo run --release -p wor-model --bin train -- --steps 1500 --out runs/tiny-th ...
saved runs/tiny-th | step 1500 | val 3.7921 | ppl 44.35 | tokens 3072000 | best 3.7687
elapsed ~447 s (~6.8k tok/s)
```

Parameter count: 1,283,456. Vocab: 1,826 (character-level).

## 3. Synthetic data + SFT

```
cargo run --release -p wor-model --bin build_sft
facts=55 sentences=10 train_pairs=25185 eval_items=155 | general_chars=4000000 sft_chars=1500000 total_chars=5500000
```

SFT: resumed at step 1500, constant LR 5e-4, 1500 more steps.

```
saved runs/tiny-th-sft | step 3000 | val 3.9148 | ppl 50.14 | tokens 6144000 | best 3.7687
```

## 4. Head-to-head on the same 155-item eval

| System | facts (55) | structure (20) | arithmetic (40) | tool (40) | total |
|---|---|---|---|---|---|
| Base TinyGPT (1500 steps) | 0 | 0 | 0 | 0 | **0/155 (0%)** |
| TinyGPT + SFT (3000 steps) | 0 | 0 | 0 | 0 | **0/155 (0%)** |
| Hybrid rules + facts + calc | 55 | 20 | 40 | 40 | **155/155 (100%)** |

Commands:

```
cargo run --release -p wor-model --bin eval -- --model runs/tiny-th
cargo run --release -p wor-model --bin eval -- --model runs/tiny-th-sft
cargo run --release -p wor-model --bin eval_hybrid
```

## 5. Generalization probes for the hybrid

| Probe set | Score | Meaning |
|---|---|---|
| 10 paraphrases used to add aliases | 10/10 | regression after fixes |
| 10 fresh paraphrases, never used for rules | 5/10 before tuning | honest generalization number at the time |
| same 10, after adding reverse lookup | 6/10 | reverse lookup fixed (โตเกียว -> ประเทศญี่ปุ่น); remaining misses: Thai number words, ประโยค...มีประธานอะไร, word order without slashes, กี่แห่ง |

Reverse lookup now answers `โตเกียวเป็นเมืองหลวงของประเทศอะไร -> ประเทศญี่ปุ่น` and
`เยนเป็นเงินของประเทศอะไร -> ประเทศญี่ปุ่น`. This was a missing index, not a model limitation.

## 6. Calculator

```
cargo run --release -p wor-model --bin calc -- "9.8 - 9.11"   -> 0.69
cargo run --release -p wor-model --bin calc -- "2 + 3 * 4"     -> 14
```

Tool calls `[[calc:...]]` are resolved and compared numerically with tolerance 1e-6.

## 7. Tests

```
cargo test -p wor-model
31 passed, 0 failed
```

Coverage: tokenizer round-trip, corpus windows, causal-mask invariance, forward shapes,
AdamW loss reduction, checkpoint round-trip, deterministic sampling, wiki cleaning,
synthetic determinism, tool pairs, eval scoring by category, calculator precedence,
hybrid math/facts/composed sentences, unknown-question refusal.

## 8. Honest limits

- The tiny model is undertrained: 3.07M tokens is ~0.44 epochs of the 7.0M-token corpus;
  SFT saw ~0.6 epochs of the 5.2M mixed corpus. 0/155 does not prove weights cannot learn;
  it proves this budget did not.
- The 155/155 hybrid result is on the same template family used to design the rules.
  The fresh-paraphrase number (5/10) is the fair generalization estimate.
- A longer run (10k base steps + 5k SFT, ~75 min CPU) is untested.
- CUDA is compile-gated and unverified on this machine.

## 9. The method as the training target

`Knowledge::plan` returns a typed `Plan` before any answer is produced:

```
$ cargo run --release -p wor-model --bin ask -- --question "โตเกียวเป็นเมืองหลวงประเทศอะไร" --plan
{
  "tool": "lookup",
  "relation": "capital",
  "query": "โตเกียว",
  "reverse": true
}
```

The same question through the executor returns `ประเทศญี่ปุ่น`. This separates "how to find"
from "the answer" and makes plan accuracy a direct metric for the router. 33 tests pass,
including `router_returns_calc_lookup_and_unknown_plans`.

## 10. Router: generation vs classification

Teacher-labelled data: 13,345 train / 215 held-out (synonym + alias styles never trained).

```
# generative student: TinyGPT resumed for 3,000 steps
saved runs/router | step 6000 | val 4.0679 | ppl 58.44
plan exact 0/215 (0.0%) | intent 0/215 (0.0%) | answer 10/215 (4.7%)

# classification student: 4,096-dim char 1-3 grams + softmax/AdaGrad
samples=13345 labels=["calc","lookup","structure","unknown"] dim=4096 train_accuracy=100.0%
intent accuracy 214/215 (99.5%)
probe accuracy 9/10 (fresh questions written after training)
```

The single confusion is `วันเกิดคุณคือวันไหน` (unknown -> lookup). Probe misses:
`ประโยค แมวกินข้าว มีประธานอะไร` (structure -> lookup). The generative model produced fragments
such as `กขวงcalc|||al`, which is a capacity/format failure, not a data shortage.

Conclusion: intent is a classification task; a ~100 KB model (16,384 weights) beats a 5 MB generative model here.
Slots still need extraction/rules, facts stay in `facts.tsv`, arithmetic stays in `calc`.

## 11. End-to-end: rules + classifier fallback

Commands:

```
cargo run --release -p wor-model --bin eval_hybrid -- --classifier runs/router_clf.json
cargo run --release -p wor-model --bin eval_hybrid -- --eval target/test-tmp/fresh.jsonl --classifier runs/router_clf.json
```

| Eval set | Result | Fallbacks |
|---|---|---|
| 155 template items | 155/155 (100%) | 0 |
| 10 tuned paraphrases | 10/10 | 0 |
| 10 earlier held-out paraphrases | 10/10 | 1 rescued |
| 10 fresh paraphrases written before the run | 10/10 | 1 rescued |

The single fallback on both 10-item sets was Thai word arithmetic (`ห้าบวกห้า` -> `5+5` via
`normalize_number_words`). Rules handled the rest. Caveat: 10 fresh items is a smoke test, not a
generalization benchmark; the tuned 10/10 must not be read as held-out performance.

## 12. Personal notebook (external memory)

Commands exercised in separate processes (so persistence is real, not in-memory):

```
ask --notes target/test-tmp/demo-notes.jsonl --question "จำไว้ว่า drink = กาแฟดำ"
-> จดแล้ว: drink = กาแฟดำ

ask ... --question "จำอะไรเกี่ยวกับ drink"
-> drink = กาแฟดำ

ask ... --question "จำไว้ว่า drink = ชาเขียว"
ask ... --question "จำอะไรเกี่ยวกับ drink"
-> drink = ชาเขียว            (newest wins)

ask ... --question "ลืม drink"
-> ลืมแล้ว: drink
ask ... --question "จำอะไรเกี่ยวกับ drink"
-> ไม่พบข้อมูลที่ตรงกับ: drink  (tombstone hides history)
```

Storage: `runs/notes.jsonl`, one JSON object per line, append-only; delete writes `deleted:true`.
`--user` isolates namespaces. Weights are untouched. 3 notes tests pass.

## 13. calc crate — exact olympiad math

`crates/calc` is now a real workspace member with 5 passing tests.

```
cargo test -p calc -> 5 passed
calcx eval "1/3 + 1/6"      -> 1/2
calcx eval "0.1 + 0.2"      -> 3/10
calcx factor 360            -> 2^3 * 3^2 * 5
calcx binom 10 3            -> 120
calcx base ff 16 10         -> 255 / 255
calcx modpow 2 10 1000      -> 24
calcx crt 2,3,2 3,5,7       -> 23
```

Modules: exact BigRational evaluator (+ - * / ^, decimals, fractions), combinatorics
(factorial/binomial/permutations/Catalan/Fibonacci), modular (pow_mod/inverse/CRT),
number theory (Miller-Rabin 64-bit, Pollard rho factorization, divisors, sieve), base 2-36.
Limits: exponent |e| <= 10,000; factoring is 64-bit; no symbolic variables yet.

## 14. Exact math, computer engineering, astro core

```
ask "1/3 + 1/6 เป็นเศษส่วนเท่าไร"  -> 1/2      (Plan::Exact, BigRational)
ask "0.1 + 0.2 เป็นเศษส่วนเท่าไร"  -> 3/10
ask "2^100 เท่ากับเท่าไร"           -> 1267650600228229401496703205376
ask "9.8 - 9.11"                  -> 0.69     (float path unchanged)

cargo test -p calc -> 8 passed   (5 olympiad + 3 computer)
calcx bits -1 8                   -> 11111111
calcx signed 11111111             -> -1
calcx amdahl 0.5 2                -> 1.3333
calcx size "1.5 GB"               -> 1500000000

cargo test -p astro -> 2 passed
astrox sun 3 21                   -> ราศีเมษ (Aries)
astrox animal 2024                -> มังกร (Dragon)
```

Astro ships only calculations that need no ephemeris. BaZi, natal charts and human design are
explicitly not implemented rather than approximated.

## 15. Personal AI Agentic (Phases 1–7 MVP)

```
cargo test -p wor-plugin  -> 4 passed
cargo test -p wor-sandbox -> 3 passed (echo, timeout, path jail)
cargo test -p wor-client  -> 2 passed (request shape, empty key)
cargo test -p wor-agent   -> 5 passed (notes, tools, shell, transcript, tool loop, memory)
cargo run -p wor-agent --bin eval_agent -- --classifier runs/router_clf.json
-> agent eval 22/22 (100.0%)

cargo run -p wor-agent --bin personal -- --classifier runs/router_clf.json \
  --ask "โตเกียวเป็นเมืองหลวงประเทศอะไร"
-> ประเทศญี่ปุ่น

cargo run -p wor-agent --bin personal -- --ask "/calc 1/3 + 1/6"
-> 1/2

cargo run -p wor-agent --bin personal_tui -- --help
-> Personal agent TUI (builds)
```

Agent architecture: explicit slash tools -> note commands -> router plan -> classifier fallback ->
API brain with `TOOL name args` loop -> explicit refusal. Personal notes are injected into the API
system prompt when relevant. The API client uses native TLS and never logs the key.

## 16. Advanced calc, code execution and deep charts

```
calcx solve "3^x = x^9" 0 30   -> x = 1.1508248213, x = 27
calcx linear "2x+3y=13" "x-y=1" -> x = 3.2, y = 2.2
cargo test -p calc -> 12 passed (8 exact/computer + 4 solver)

/code python|print(6*7)  -> 42
/code node|console.log(2+2) -> 4
/code shell|echo hi -> hi
cargo test -p wor-plugin -> 6 passed

astrox chart 2024-06-15 12:00 7 13.75 100.5
-> Western: Sun 24°15' Gemini, Moon 5°12' Libra, Ascendant 19°38' Virgo
-> Vedic: Lahiri sidereal + nakshatra/pada
-> BaZi: 甲辰 / 庚午 / 庚戌 / 壬午
cargo test -p astro -> 8 passed
```

Ephemeris: `pleiades-vsop87` (MIT/Apache), tropical geocentric. Moon is a low-precision
Meeus formula (~0.3°). Native provider tool-calls are not implemented; the agent uses the
text protocol `TOOL <name> <args>`.

## 17. Coding harness (wor-harness)

```
cargo test -p wor-plugin --test coding -> 3 passed
  read/write/patch/list/search, path escape rejected, run_command, specs

cargo test -p wor-agent --test coding_agent -> 3 passed
  e2e: read calcmod.py -> apply_patch a-b to a+b -> run python test_calc.py -> ok
  read-only denies writes; text protocol fallback works

cargo test -p wor-client -> 5 passed
  request shape, tool messages, native tool_call parsing, Anthropic body

cargo run -p wor-agent --bin harness -- --help
-> provider-agnostic coding harness with modes read-only/ask/allow
```

Providers: DeepSeek/OpenAI/Ollama/custom use OpenAI-compatible native tools; Anthropic uses the
text `TOOL <name> <args>` fallback. Permission `ask` prompts on stdin before writes/shell.
Remaining for OpenCode parity: coding TUI with approval modal, session resume, repo map,
compaction, LSP/MCP, desktop shell.

## 18. Coding TUI + resumable sessions

```
cargo test -p wor-agent --test session -> 1 passed
  task/answer events written; new agent resumes 1 turn (history_len=2)

cargo test -p wor-agent --test provider -> 2 passed
  deepseek/ollama model mapping; unknown/custom rejected

cargo test -p wor-agent --test coding_agent -> 3 passed
  e2e patch+run, read-only denial, text fallback

cargo run -p wor-agent --bin harness_tui -- --help
-> coding TUI with root/provider/model/mode/session/resume flags

cargo test -p wor-agent --test tui -> 2 passed
  approval round-trip allow/deny; diff preview

cargo test --workspace -> 94 passed
```

TUI state: chat pane, tool trace, diff pane, approval modal (y/n) for writes/shell, session status.
Sessions are append-only JSONL with task/tool/tool_result/answer events. Live provider calls require
an API key (not provided in this environment).

## 19. Repo map + context compaction

```
cargo test -p wor-agent --test repo_map -> 3 passed
  indexes files/symbols, skips target/, ranks session.rs before main.rs, bounded context,
  tool output compaction

cargo run -p wor-agent --bin harness -- --root . \
  --print-context "session resume repo map" --context-budget 1200
-> 115 files indexed; ranks crates/agent/src/repo_map.rs, coding.rs, lib.rs, session.rs

cargo test -p wor-agent --test coding_agent -> 4 passed
  includes system_prompt_injects_a_bounded_repo_map
```

RepoMap walks the workspace (skipping target/.git/.wstack/runs), extracts symbols for Rust, Python,
JS/TS and Go, ranks files by task terms, and truncates to the character budget. CodingAgent injects
the map into the system prompt and compacts tool results to 8,000 chars (head + tail).

## 20. LSP diagnostics

```
cargo test -p wor-plugin --test lsp -> 2 passed
  fake JSON-RPC server: initialize -> didOpen -> publishDiagnostics -> parsed
  tool formats "file:line:col error: message [source]"

cargo run -p wor-agent --bin harness -- --root lsp-demo --diagnostics src/main.rs --lsp-timeout 40
-> lsp-demo\src/main.rs:2:22 error: mismatched types
   expected `i32`, found `&str` [rustc]
   lsp-demo\src/main.rs:2:16 hint: expected due to this [rustc]

cargo test --workspace -> 100 passed
```

LSP client: Content-Length framing, stdio reader thread, request/response matching, server-request
replies, didOpen, diagnostics settle window, timeout, child kill on drop. Servers: rust-analyzer,
pyright-langserver, typescript-language-server, gopls, clangd. rust-analyzer component was installed
with \`rustup component add rust-analyzer\`.

## 21. MCP client (stdio + HTTP JSON-RPC)

```
cargo test -p wor-plugin --test mcp -> 3 passed
  stdio: initialize -> tools/list -> tools/call echo
  registry: mcp_echo_echo registered with inputSchema
  HTTP: fake JSON-RPC server, initialize/list/call over POST

cargo run -p wor-agent --bin harness -- --root . \
  --mcp-config crates/agent/examples/mcp_echo.json --list-tools
-> mcp_echo_echo: [echo] Echo the provided text back

cargo run -p wor-agent --bin harness -- --root . \
  --mcp-config crates/agent/examples/mcp_echo.json \
  --call-tool mcp_echo_echo --tool-args '{"text":"hello mcp"}'
-> hello mcp

cargo test --workspace -> 103 passed
```

MCP config is JSON with stdio (command/args) or http (url). Tools are namespaced
`mcp_<server>_<tool>`, registered with their JSON input schema, and available to CodingAgent/TUI.
stdio uses newline-delimited JSON-RPC; HTTP uses POST JSON-RPC with `Mcp-Session-Id` passthrough and
SSE `data:` parsing.

## 22. Streaming, retry and desktop shell

```
cargo test -p wor-client --test stream -> 2 passed
  SSE deltas "hel"+"lo" -> "hello"; 500,500,200 -> retry then "ok"

cargo test -p wor-agent --test coding_agent -> 5 passed
  streaming deltas reach the reporter (hel, lo)

cargo test --workspace -> 107 passed
```

Client: `stream()` parses SSE `data:` chunks into content deltas and accumulates streamed
`tool_calls`; `send_with_retry` retries 429/5xx/transport with 200ms exponential backoff
(max_retries=3). Anthropic retries too. TUI shows a live streaming bubble and clears it on the
final answer.

Desktop: `apps/desktop/src-tauri` (Tauri 2, static `ui/index.html`), command `run_task` builds a
CodingAgent and returns trace + answer. API key from env; desktop MVP uses allow mode.

## 23. Live provider run + desktop build (final)

```powershell
cargo run -p wor-agent --bin harness -- --root live-demo \
  --provider ollama --model lfm3:1.7b --mode allow \
  --session target/live-session2.jsonl \
  --task "Fix the bug in calcmod.py so that python test_calc.py passes"
```

Actual trace:

```
→ read_file calcmod.py
← def add(a, b): return a - b
→ read_file test_calc.py
← from calcmod import add ... assert add(2, 3) == 5
→ apply_patch calcmod.py return a - b --- return a + b
← patched ...calcmod.py
→ run_command python test_calc.py
← exit=Some(0) stdout: ok
→ read_file calcmod.py
← def add(a, b): return a + b
Fixed calcmod.py ... test now exits with code 0 and prints ok.
```

```
python live-demo/test_calc.py -> ok
target/live-session2.jsonl -> task/tool/tool_result/answer events
cargo build -p wor-desktop -> Finished dev profile (Tauri 2)
```

Live provider: Ollama `lfm3:1.7b` (OpenAI-compatible), native tool calls, real file patch and test.
Desktop shell: `apps/desktop/src-tauri` compiled; UI invokes `run_task`.
Streaming: client SSE tests + agent delta reporter test.

## 24. TUI-first interface

```
cargo test -p wor-agent --test tui_app -> 2 passed
  renders chat + tool trace + streaming text + diff + approval modal
  answer clears the streaming bubble

cargo test -p wor-agent --test tui -> 2 passed
  approval allow/deny round-trip; diff preview

cargo run -p wor-agent --bin harness_tui -- --snapshot
-> deterministic frame with header, chat, diff pane and permission modal
```

Snapshot evidence:

```
┌ wor-harness ─────────────────────────────────────────────┐
│root: live-demo | model: lfm3:1.7b | mode: ask | approval required
└───────────────────────────────────────────────────────────┘
┌ chat ───────────────────────────┐┌ diff ─────────────────┐
│you> Fix calcmod.py ...          ││- return a - b          │
│tool> → apply_patch calcmod.py   ││+ return a + b          │
│ → permission required: run_command python test_calc.py    │
│   [y] allow   [n] deny                                    │
└──────────────────────────────────┘└───────────────────────┘
```

Desktop GUI verified in section 26: the WebView2 data-folder failure was fixed with an explicit
data directory and a portable fallback chain.

## 25. TUI one-shot task with live streaming + approvals

The TUI can now take a task on the command line, stream deltas, show the approval modal, and exit
when the task finishes. This is the same binary the interactive user runs; the flags only automate
typing and approval for evidence collection.

```
cargo run -q -p wor-agent --bin harness_tui -- ^
  --root live-demo --provider ollama --model lfm3:1.7b --mode ask ^
  --task "Fix the bug in calcmod.py so that python test_calc.py passes. Read the files first, patch the bug, then run the test." ^
  --auto-approve --approval-delay-ms 800 ^
  --transcript .wstack/qa/tui-events.txt ^
  --session .wstack/qa/tui-session2.jsonl
exit_code=0
```

Transcript (abridged; full file `.wstack/qa/tui-events.txt`):

```
approval: run_command pwd && ls -la
approval: allowed
result: exit=Some(1) ... 'pwd' is not recognized ...
tool: run_command python test_calc.py
result: exit=Some(0) ... stdout: ok
tool: read_file calcmod.py
result: def add(a, b):
    return a + b
streamed: Fixed `calcmod.py`: the `add` function was returning `a - b` ...
answer: Fixed `calcmod.py`: ...
```

Final TUI frame (rendered from the live app state after the run, `.wstack/qa/tui-final-frame.txt`):
header shows `mode: ask | ready`; chat shows tool calls/results, the `exit=Some(0)` + `ok`
test result and the agent answer; the diff pane shows `- return a - b` / `+ return a + b`.

Working tree after the run:

```
def add(a, b):
    return a + b
python live-demo/test_calc.py -> ok
```

Session JSONL (`.wstack/qa/tui-session2.jsonl`) contains the task, tool calls, tool results and
answer events. `--task` exits automatically when the run finishes; interactive mode is unchanged.

## 26. Desktop GUI: real window, approval modal, live Ollama task

The Tauri shell now boots and renders. The earlier `0x8000FFFF` / blank window had two causes:
the default WebView2 data folder (`%LOCALAPPDATA%\com.wor.harness\EBWebView`) was not writable by
the WebView2 browser process on this restricted profile, and the Tauri config `dataDirectory`
field rejects absolute paths. The app now creates the window from `setup` with an explicit
`data_directory` and a fallback chain:

1. `WOR_DESKTOP_WEBVIEW_DATA`
2. `<app local data>\EBWebView`
3. `%USERPROFILE%\.wor-harness\EBWebView`
4. `<exe dir>\.wor-webview2`
5. `<cwd>\.wor-webview2`

Evidence:

```
.wstack/qa/desktop-ui-fixed.png        window renders the task form (root, provider, model, mode, task)
.wstack/qa/desktop-simple/modal.png    real permission modal: run_command / python test_calc.py, Deny/Allow
.wstack/qa/desktop-simple/events.jsonl approval -> tool -> result (exit=0, stdout ok) -> answer
.wstack/qa/desktop-answer.png          final answer rendered in the window (allow mode)
.wstack/qa/desktop-dedup.png           streaming text replaced by one agent bubble (no duplicate)
```

Driven through the real UI (autorun + SendKeys `y`), not the headless path:

```
WOR_DESKTOP_ROOT=live-demo
WOR_DESKTOP_PROVIDER=ollama
WOR_DESKTOP_MODEL=lfm3:1.7b
WOR_DESKTOP_MODE=ask
WOR_DESKTOP_TASK="Run python test_calc.py and report its output. Do not change any files."
WOR_DESKTOP_AUTORUN=1
WOR_DESKTOP_EXIT_ON_DONE=1
WOR_DESKTOP_EVENT_LOG=.wstack/qa/desktop-simple/events.jsonl
```

Result event:

```json
{"kind":"result","text":"exit=Some(0) timed_out=false\nstdout:\nok\nstderr:\n","type":"tool"}
{"text":"Running `python test_calc.py` produced the following output: ... Exit code: `Some(0)` ... No files were modified.","type":"answer"}
```

The earlier fix task also patched `live-demo/calcmod.py` from `a - b` to `a + b` through the
desktop tool path (events `.wstack/qa/desktop-run/events.jsonl`). The system prompt now states that
commands already run in the workspace root and to use relative Windows commands, which removed the
model's `pwd`/`ls` detours on the successful run.