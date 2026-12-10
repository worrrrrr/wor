# wor — Personal AI Agentic (local-first)

A Rust workspace for a personal agent that keeps knowledge outside model weights and uses real
tools. Everything here runs on CPU; an API brain is optional.

## Crates

| Crate | Role |
|---|---|
| `wor-agent` | agent loop, CLI, TUI, session history, tool-calling loop |
| `wor-plugin` | tool registry: calc, astro, facts, notes, shell |
| `wor-knowledge` | fact table + append-only personal notebook |
| `wor-core` | `Tool` trait + atomic IO |
| `wor-client` | OpenAI-compatible chat client (native TLS) |
| `wor-sandbox` | bounded commands: timeout, output cap, cwd jail |
| `wor-model` | TinyGPT, hybrid router, intent classifier, exact plans |
| `calc` | exact rational math, number theory, computer engineering |
| `astro` | sun sign + Chinese year animal (ephemeris-free) |

## Personal agent

```powershell
# interactive CLI
cargo run -p wor-agent --bin personal -- --classifier runs/router_clf.json

# one-shot
cargo run -p wor-agent --bin personal -- --classifier runs/router_clf.json `
  --ask "โตเกียวเป็นเมืองหลวงประเทศอะไร"

# full-screen TUI
cargo run -p wor-agent --bin personal_tui -- --classifier runs/router_clf.json

# run code (opt-in)
cargo run -p wor-agent --bin personal -- --allow-code `
  --ask "/code node|console.log(2+2)"

# high-level math
cargo run -p calc --bin calcx -- solve "3^x = x^9" 0 30
cargo run -p calc --bin calcx -- linear "2x+3y=13" "x-y=1"

# deep chart: western + vedic + bazi
cargo run -p astro --bin astrox -- chart 2024-06-15 12:00 7 13.75 100.5

# golden-dialogue eval
cargo run -p wor-agent --bin eval_agent -- --classifier runs/router_clf.json
```

Commands inside the agent: `/tools`, `/calc`, `/astro`, `/facts`, `/notes`, `/shell`
(shell is opt-in with `--allow-shell`). Natural language goes through the router first, then the
intent classifier, then the optional API brain.

### API brain

```powershell
$env:OPENAI_API_KEY = "..."
cargo run -p wor-agent --bin personal -- --brain api --api-model gpt-4o-mini `
  --ask "ช่วยคิดโจทย์นี้ให้หน่อย"
```

The API loop uses a text protocol: the model may answer `TOOL <name> <args>`; the agent executes
the tool, feeds `TOOL_RESULT` back, and repeats up to 4 steps.

## Streaming, retry and desktop

- OpenAI-compatible providers stream SSE deltas (`--stream`); the TUI renders them live.
- 429/5xx and transport errors are retried with exponential backoff (up to 3 attempts).
- Desktop shell: Tauri 2 window with task form, streaming trace, permission modal and final answer.
  WebView2 data directories fall back to `%USERPROFILE%\.wor-harness` when the per-user AppData ACL
  is restricted; `WOR_DESKTOP_HEADLESS=1` still runs the agent without a window.
  API keys come from the environment (`DEEPSEEK_API_KEY`, `OPENAI_API_KEY`, `ANTHROPIC_API_KEY`).

## Coding harness (wor-harness)

Provider-agnostic coding agent in `crates/agent`:

```powershell
# DeepSeek
$env:DEEPSEEK_API_KEY = "..."
cargo run -p wor-agent --bin harness -- --root . --provider deepseek `
  --mode ask --task "find the failing test and fix it"

# OpenAI
cargo run -p wor-agent --bin harness -- --provider openai --model gpt-4o-mini --task "..."

# MCP tools (stdio + HTTP JSON-RPC, no API key needed)
cargo run -p wor-agent --bin harness -- --root . `
  --mcp-config crates/agent/examples/mcp_echo.json --list-tools
# mcp_echo_echo: [echo] Echo the provided text back

cargo run -p wor-agent --bin harness -- --root . `
  --mcp-config crates/agent/examples/mcp_echo.json `
  --call-tool mcp_echo_echo --tool-args '{"text":"hello mcp"}'
# hello mcp

# LSP diagnostics (no API key needed)
# Rust needs: rustup component add rust-analyzer
cargo run -p wor-agent --bin harness -- --root lsp-demo --diagnostics src/main.rs
# lsp-demo\src/main.rs:2:22 error: mismatched types
# expected `i32`, found `&str` [rustc]

# Inspect the bounded repo map without an API key
cargo run -p wor-agent --bin harness -- --root . `
  --print-context "session resume repo map" --context-budget 1200

# TUI snapshot (no terminal needed)
cargo run -p wor-agent --bin harness_tui -- --snapshot

# Coding TUI (approval modal + diff pane + session)
cargo run -p wor-agent --bin harness_tui -- --root . --provider deepseek --mode ask

# One-shot TUI: submit a task, stream it, auto-approve, write a transcript, exit
cargo run -p wor-agent --bin harness_tui -- --root live-demo --provider ollama `
  --model lfm3:1.7b --mode ask --task "Fix calcmod.py so python test_calc.py passes" `
  --auto-approve --transcript .wstack/qa/tui-events.txt `
  --session .wstack/qa/tui-session2.jsonl

# Ollama (local) — verified live with lfm3:1.7b
cargo run -p wor-agent --bin harness -- --root live-demo --provider ollama `
  --model lfm3:1.7b --mode allow `
  --task "Fix calcmod.py so python test_calc.py passes"

# Anthropic (text-tool fallback)
cargo run -p wor-agent --bin harness -- --provider anthropic --model claude-sonnet-4-5 --task "..."
```

Tools: `read_file`, `write_file`, `apply_patch`, `list_dir`, `search_text`,
`run_command`, `git_status`, `git_diff`.

Permission modes: `read-only` (reads only), `ask` (stdin approval for writes/shell),
`allow` (unattended). Native tool-calls are used for OpenAI-compatible providers;
Anthropic and any text-only model use the `TOOL <name> <args>` fallback.

CodingAgent indexes the workspace (files + symbols, skipping target/.git/runs), injects a
bounded repo map into the system prompt (`--context-budget`), and compacts tool output.
Sessions are append-only JSONL (`runs/harness-session.jsonl`). Use `--resume` to load
previous task/answer turns; the TUI shows tool calls, a diff pane for patches, and an approval
modal for writes/shell when `--mode ask`.

MCP servers are configured in JSON (`{\"servers\":[{\"name\",\"transport\":\"stdio\"|\"http\",...}]}`)
and their tools are registered as `mcp_<server>_<tool>` with their input schemas. The agent also exposes `lsp_diagnostics <path>`, which starts the language server, opens the
document and returns publishDiagnostics (rust-analyzer, pyright, typescript-language-server,
gopls, clangd). The end-to-end test `crates/agent/tests/coding_agent.rs` performs a real fix:
read `calcmod.py`, patch `a - b` → `a + b`, run `python test_calc.py`, assert `ok`.

## Tests

```powershell
cargo test --workspace
```

## Honest limits

- This is a working MVP of every phase, not feature parity with commercial assistants.
- The 1.28M language model is not the answer engine; rules, classifier and tools are.
- Shell sandbox limits cwd/time/output; it is **not** an OS container.
- Astro natal charts (BaZi, vedic, western houses, human design) still need an ephemeris.
- The API brain is text-protocol tool calling; native tool-call APIs are a future adapter.
