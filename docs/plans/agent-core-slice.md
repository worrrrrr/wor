# Plan: first real slice of `crates/agent`

Scope is fixed by the dispatched task. Do not redesign other crates, do not
touch `apps/web`, `installer/`, or `packaging/`, do not touch `wip/web-rework`.

## Definition of done

- `cargo test -p wor-agent` passes with tests for: tool call then final answer,
  step limit, missing `WOR_API_KEY`, `read_file` outside its root.
- `cargo build -p wor-cli` succeeds and `wor-cli agent ask "hi"` with no key
  prints one line and exits 1.
- Work is committed on `feat/agent-core` (no push, no PR).

## Tasks

1. `crates/agent/Cargo.toml` — add `reqwest` (json, rustls-tls), `serde`,
   `serde_json`, `tokio` (rt, time); dev: tokio macros. All already in
   `Cargo.lock`.
2. `crates/agent/src/error.rs` — `AgentError` with `Display`/`Error`, matching
   the workspace's manual-enum style; `MissingApiKey` is a distinct variant.
3. `crates/agent/src/config.rs` — `Config::from_env`, `Config::from_lookup`
   (test seam; edition 2024 makes `env::set_var` unsafe, and the crate forbids
   unsafe), defaults `https://api.deepseek.com/v1`, `deepseek-flash`, 16 steps.
4. `crates/agent/src/chat.rs` — OpenAI-compatible message/tool-call/response
   types, `Transport` trait (boxed future so it stays object-safe), real
   `OpenAiTransport` over `reqwest`, and a pure response parser.
   Proof: unit test parses a canned `chat/completions` body.
5. `crates/agent/src/tool.rs` — object-safe `Tool` trait, `ToolSet`, built-ins
   `read_file` (root-confined, size-capped), `list_dir` (root-confined), `now`.
   Proof: unit tests for inside/outside root and oversize rejection.
6. `crates/agent/src/agent.rs` — async loop: model call → run tool calls →
   append assistant/tool messages → repeat; stop on plain text or max steps.
   Proof: scripted fake transport tests for both stops.
7. `crates/cli` — `agent ask` command with `--model`, `--base-url`,
   `--max-steps`; add `CliError::Agent`; update `USAGE` and `main.rs` exit map.
   Proof: parser unit tests, then real binary run with no key.
8. Verify: `cargo fmt --check`, `cargo test -p wor-agent`, `cargo build -p wor-cli`,
   manual no-key run, `git diff --check`, self-review of the full diff.
