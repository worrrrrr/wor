# Coding harness plan (wor-harness)

Goal: a real, provider-agnostic coding agent that reads and edits a workspace, runs commands
behind permissions, streams, resumes sessions, and exposes both a TUI and a desktop window.

This file tracks the harness separately from the locked `wor-model` plan (`plan.json`), which is
about the from-scratch language model. The harness is the product surface.

## Invariants

1. Tools execute for real (no canned outputs); read/write/shell go through the path jail and sandbox.
2. Provider-agnostic: OpenAI-compatible (DeepSeek/OpenAI/Ollama/custom) and Anthropic adapters.
3. Permission modes are `read-only`, `ask`, `allow`; every write/shell call is gated in `ask`.
4. Streaming and session history are observable; no hidden fallbacks that fake success.
5. TUI and desktop share `crates/agent`; neither reimplements the agent loop.

## Tasks

| ID | Task | Status | Evidence |
|---|---|---|---|
| H01 | Coding tools + path jail + permissions | passed | `crates/plugin/src/coding.rs`, `crates/agent/tests/coding_agent.rs` |
| H02 | Native tool calls + text fallback + Anthropic | passed | `crates/client/src/lib.rs`, live Ollama |
| H03 | Sessions JSONL + resume + transcripts | passed | `.wstack/qa/tui-session2.jsonl` |
| H04 | Repo map + bounded context + tool-output compaction | passed | `coding_agent.rs` context tests |
| H05 | LSP diagnostics via rust-analyzer | passed | `lsp-demo` E0308 run |
| H06 | MCP stdio + HTTP, `mcp_<server>_<tool>` | passed | `--list-tools` / `--call-tool` run |
| H07 | SSE streaming + 429/5xx retry | passed | client tests + live Ollama deltas |
| H08 | TUI: streaming, diff pane, approval modal, snapshot | passed | `.wstack/qa/tui-final-frame.txt` |
| H09 | TUI one-shot `--task` with transcript and auto-approval | passed | EVIDENCE section 25, live fix of `calcmod.py` |
| H10 | Desktop Tauri window: form, streaming, approval modal, answer | passed | EVIDENCE section 26; `.wstack/qa/desktop-simple/modal.png` |
| H11 | NSIS installer (current user, embedded WebView2 bootstrapper) | in progress | `target/release/bundle/nsis` |
| H12 | Cloud-provider live verification | blocked | no API keys in this environment |

## Verification commands

```powershell
cargo test --workspace
cargo run -q -p wor-agent --bin harness_tui -- --snapshot
cargo run -q -p wor-agent --bin harness_tui -- --root live-demo --provider ollama --model lfm3:1.7b `
  --mode ask --task "Fix calcmod.py so python test_calc.py passes" --auto-approve `
  --transcript .wstack/qa/tui-events.txt --session .wstack/qa/tui-session2.jsonl
npx --yes @tauri-apps/cli build --bundles nsis
```