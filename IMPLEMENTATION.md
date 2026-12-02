# WOR Product Implementation State

This file is the persistent execution state for building the WOR application. It is not a proposal or a list of ideas. The coding agent must execute the milestones in order and maintain this file as work progresses.

## Product goal

Build WOR as one AI Agent Workbench with three usable interfaces:

- **Desktop:** a native Rust desktop application.
- **TUI:** an interactive terminal application.
- **Web:** a SvelteKit application.

All interfaces must use the same Rust application services, domain behavior, agent runtime, provider integration, and persisted data. Do not implement three independent products or duplicate business logic in the UI layers.

## Scope boundary

M0–M8 complete the Workbench: shared application services, persistence, provider execution (including tool calls), and the Desktop, TUI, and Web interfaces. The domain crates `agent`, `auto`, `context`, `scripts`, and `astro` are separate future work; they remain labeled scaffolds and are **not** deliverables of this roadmap. They must not be reported as implemented.

## State machine rules

The agent must follow these rules on every implementation session:

1. Read `AGENTS.md`, this file, and `.agents/skills/project-implementation/SKILL.md` before modifying product code.
2. Resume from **Current milestone**. Do not restart completed milestones.
3. Work on the first incomplete milestone whose dependencies are satisfied.
4. Inspect the real repository before deciding what to create. Reuse existing crates and modules wherever they fit.
5. Implement the milestone, run its required checks, inspect the diff, and only then mark it `DONE` and check its box.
6. After marking a milestone `DONE`, immediately continue with the next milestone. Do not stop to ask the user to approve each phase or choose ordinary technical details.
7. If a milestone cannot be completed because of a genuine external blocker, mark it `BLOCKED`, explain the exact blocker and evidence, and continue with independent milestones. Never mark unfinished work as done.
8. If the session must stop because of execution, context, or environment limits, save the exact current status, completed work, failing checks, and next concrete action here. Resume from that state in the next session.
9. Update this file whenever a milestone changes status and before ending a session. Keep the progress summary factual and concise.
10. Never claim a feature works unless it is implemented and verified. A screenshot, mockup, placeholder, or successful compile alone does not prove an interactive feature is complete.

### Status values

Use exactly one status per milestone:

- `NOT_STARTED`: no implementation work has begun.
- `IN_PROGRESS`: implementation is underway.
- `BLOCKED`: a specific dependency or external requirement prevents progress.
- `DONE`: deliverables and acceptance checks for that milestone are complete.

A milestone is not `DONE` merely because its plan, types, empty files, or UI mockups exist.

## Current execution state

- **Overall status:** COMPLETE
- **Current milestone:** None — M0–M8 complete
- **Last completed milestone:** M8 — Documentation and handoff
- **Next action:** None required. Keep `IMPLEMENTATION.md`, README, and tests in sync with future changes; model-initiated tool calls remain documented deferred work.
- **Last updated:** 2026-12-02
- **Active blockers:** None known.

## Milestones

### M0 — Repository audit and technical decisions

**Status:** DONE

- [x] Inspect all workspace manifests, source trees, existing tests, and current application entry points.
- [x] Identify which existing crates already own agent, context, model, command, security, and shared application responsibilities.
- [x] Inspect the current desktop and CLI implementation before choosing UI frameworks or replacing anything.
- [x] Decide and record the concrete dependency direction and how all three interfaces will call the same Rust application services.
- [x] Select compatible implementation technologies for native Desktop, TUI, Web, persistence, provider integration, and Web streaming. Make these decisions independently; do not ask the user to choose.
- [x] Check the Cargo workspace layout for the SvelteKit app and configure workspace membership/exclusions correctly.
- [x] Record concise decisions and rationale in this file, then start M1 in the same work session.

**Exit criteria:** Repository facts and technology decisions are recorded with evidence from the actual code and manifests. This milestone must not end with an architecture proposal only.

### M1 — Shared application foundation

**Status:** DONE

- [x] Define the shared domain models and application contracts needed by every interface.
- [x] Implement cohesive application services for agent, conversation, message, provider settings, and application settings.
- [x] Implement persistent storage for agents, conversations, messages, and settings.
- [x] Ensure data survives application restarts.
- [x] Implement consistent error types, validation, and application events.
- [x] Add unit and integration tests for persistence, validation, and service behavior.

**Exit criteria:** Shared Rust services can create, read, update, and delete core records; tests prove persistence and service behavior. UI-specific code does not own domain logic.

### M2 — Model providers and agent execution

**Status:** DONE

- [x] Define a provider abstraction independent of UI and vendor-specific APIs.
- [x] Implement a deterministic Demo Provider that works without credentials and is clearly identified as demo output.
- [x] Implement at least one real API provider using configuration/environment variables; never commit API keys.
- [x] Support provider/model selection and useful connection/configuration errors.
- [x] Implement agent instructions, conversation context assembly, request execution, cancellation where practical, and streaming where supported.
- [x] Integrate tool definitions/execution with the existing command and security responsibilities; require explicit policy checks before executing tools.
- [x] Add tests for provider behavior, errors, streaming/event mapping, and tool permission decisions.

**Verification note:** the OpenAI-compatible adapter was exercised against a live local Ollama server (`lfm3:1.7b`) on 2026-12-02 through `POST /api/conversations/{id}/run`; the reply was exactly `OLLAMA_OK`. The same run produced 7 `assistant_delta` SSE events plus `message_appended`. No remote vendor endpoint has been exercised.

**Tool-call caveat:** tool policy, registry, and the guarded executor boundary are implemented and tested. The provider adapter now sends tool definitions, parses streamed `tool_calls`, and the Workbench runs a bounded policy-checked tool loop. Verified live against Ollama `lfm3:1.7b` with an `echo` tool: the model called `echo`, the policy allowed it, and the final reply was exactly `OLLAMA_TOOL_OK`. Tool exchanges stay inside the run; only the final assistant message is persisted.

**Exit criteria:** A conversation can be executed through the shared Rust services with Demo Provider and at least one real provider adapter. Demo output must never be represented as real model output.

### M3 — Shared application interface and Web transport

**Status:** DONE

- [x] Finalize the application-service API used by Desktop, TUI, and Web.
- [x] Implement a local backend/API boundary for the Web app without moving agent logic into TypeScript.
- [x] Support creating and listing agents and conversations, retrieving messages, sending messages, and receiving streamed response events.
- [x] Add request validation, error responses, lifecycle handling, and a health/readiness endpoint.
- [x] Add API and service integration tests.

**Verification note:** `apps/server` (axum) exposes health/readiness, agent/conversation/message/settings CRUD, Demo/configured-provider execution, and per-conversation SSE. Six integration tests pass. A live Ollama run produced 7 streamed delta events and a persisted assistant message.

**Exit criteria:** A client can drive the same application services through the API, including receiving a model response stream. No duplicate business logic exists in the API layer.

### M4 — Interactive TUI

**Status:** DONE

- [x] Turn the existing CLI package into an interactive TUI application.
- [x] Implement navigation between agents and conversations.
- [x] Implement message history, input editing/submission, and response streaming.
- [x] Implement provider/settings access needed for the MVP.
- [x] Implement keyboard navigation, loading, empty, error, and cancellation states.
- [x] Add tests for state transitions and the non-visual application logic.

**Verification note:** `cargo run -p wor-cli -- tui` starts in a real console and stays running (launch smoke test). 22 CLI tests cover navigation, inline create, message submission, provider toggle, streaming deltas, completion reload, cancellation, and a `TestBackend` render that shows agents, conversations, chat, and status. The same `run_agent` path is already live-verified with Ollama through the server; the TUI itself was not driven by an automated PTY.

**Exit criteria:** The TUI launches, can create/select an agent and conversation, send a message through the shared Rust services, display the response, and reload persisted history.

### M5 — Native Desktop application

**Status:** DONE

- [x] Replace the desktop placeholder with a working native Rust desktop application.
- [x] Implement application window, navigation, agent management, conversation list, chat, and settings.
- [x] Connect UI actions to the shared Rust application services.
- [x] Implement response streaming and responsive loading/error/empty states.
- [x] Ensure data is shared with the TUI and Web through the same persistence and service contracts.
- [x] Add tests for the desktop integration boundary where practical.

**Verification note:** `cargo build -p wor-desktop` succeeds and the native window stayed alive for 4 seconds in a launch smoke test. Six state tests cover loading, inline create, send/run, streamed deltas, provider validation, and completion reload. The desktop was not driven by UI automation; the shared `run_agent` path is live-verified through Ollama elsewhere.

**Exit criteria:** Desktop launches as a real native application and can create/select an agent, converse through the shared services, and reopen persisted history.

### M6 — SvelteKit Web application

**Status:** DONE

- [x] Create the Web app under `apps/web` using SvelteKit.
- [x] Implement a clean, responsive application shell and navigation.
- [x] Implement workspace/dashboard, agent management, conversations, chat, and settings.
- [x] Connect to the Rust API; keep provider, agent, tool, and persistence logic in Rust.
- [x] Display streamed responses and correct loading, empty, validation, and error states.
- [x] Add appropriate Web tests and a documented development command.

**Verification note:** SvelteKit 3.2 / Svelte 5 / Bun build passes; `svelte-check` reports 0 errors; 8 Vitest unit tests pass. `wor-server` serves the built SPA (API still takes precedence; an SPA deep route returns 200 with `index.html`). Browser flow verified with agent-browser: created agent `Web Agent` and conversation `Web Chat`, sent `hello from web`, received `[demo] Received: hello from web`, reload preserved history, switched provider in the UI to Ollama `lfm3:1.7b`, and received exactly `WEB_OLLAMA_OK`.

**Exit criteria:** Web starts locally, connects to the Rust backend, can create/select an agent and conversation, send a message, display the response, and reload persisted history.

### M7 — Cross-interface integration and hardening

**Status:** DONE

- [x] Verify Desktop, TUI, and Web use the same application services and data.
- [x] Verify an agent/conversation created in one interface is visible in the others.
- [x] Verify provider configuration, Demo Provider, and real provider error paths.
- [x] Verify streaming, cancellation, persistence, and restart behavior.
- [x] Run formatting, focused tests, workspace checks/tests, and each app's build/run commands.
- [x] Fix failures caused by the implementation; do not hide or weaken tests to obtain a pass.
- [x] Review security boundaries for tool execution and secret handling.

**Verification note:** one SQLite file was created through the API, both the TUI and Desktop launched against it, the server restarted, and the same agent/conversation/message IDs were returned; Demo returned `[demo] Received: created via API`. An unreachable provider returned HTTP 502 with `kind: "provider"`. A new service test opens three `Workbench` instances on one file and shares writes. `cargo fmt --all --check`, `cargo test --workspace`, `cargo check --workspace`, `bun run lint/check/test/build`, and all three app builds pass.

**Review notes:** the HTTP API is unauthenticated but binds `127.0.0.1` by default and warns on non-loopback addresses; provider keys come only from `WOR_API_KEY` and are never stored or logged; tool execution is deny-by-default and denied tools never reach the executor. Remaining risk: model-initiated `tool_calls` are still deferred (see Blockers), and there is no multi-user authentication, which is outside the local-workbench scope.

**Exit criteria:** The cross-interface MVP workflows work and the relevant checks pass. Any unavailable environment-dependent verification is explicitly documented with evidence.

### M8 — Documentation and handoff

**Status:** DONE

- [x] Update root README with verified setup, build, run, and test commands for all three interfaces.
- [x] Document provider configuration and safe API-key setup.
- [x] Document architecture and the ownership of shared services versus UI layers.
- [x] Remove obsolete placeholder instructions and clearly label remaining limitations.
- [x] Verify documentation against actual manifests, commands, and behavior.
- [x] Update this state file with final status and remaining work.

**Verification note:** README now documents Rust 1.95/Bun 1.4 requirements, shared-service architecture, all Desktop/TUI/Web/server commands, environment variables, Ollama setup, the unauthenticated loopback warning, and the remaining scaffolds. `crates/README.md` records the `models ← app ← interfaces` ownership rule, and `apps/web/README.md` documents the Web workflow. Commands were executed during the M0–M8 work; the final sweep is recorded in the progress log.

**Exit criteria:** A developer can clone the repository, configure the required environment, run each interface, and understand what is implemented versus still planned.

## Technical decisions

Record decisions made during M0 here. Include the selected option, why it fits the existing repository, and any meaningful trade-off. Do not record guesses as facts.

### Verified repository and environment facts

- All Rust crates except `wor-cli`/`wor-desktop` scaffolds were empty stubs; `wor-calc` has real code and `wor-cli` already exposes `eval`, `diff`, `solve`, `help`, and `--version` (commit `97b0b33`).
- `wor-desktop` is still a `println!` placeholder. There is no `apps/web` directory yet.
- Rust 1.99.1, Cargo 1.99.1, Bun 1.4.4, Node 26.13.0 are installed.
- Material Icon Theme 5.40.0 (installed locally) maps `app → folder-app`, `store → folder-store`, `database → folder-database`, `api → folder-api`, `server → folder-server`, `web → folder-public`.
- `cargo metadata` lists `wor-model`, `wor-app`, and the existing crates; `apps/*` is a workspace member glob, so a JS-only `apps/web` must be excluded from Cargo.

### D1 — Shared service layer in a new `crates/app`

Every interface calls `wor-app::Workbench`; `crates/models` holds data-only types. Dependency direction is `models ← app ← {cli, desktop, server}`. UIs never open the database or own validation/business rules.

Rationale: no existing crate owns cross-cutting application use cases; `core` must stay foundational, `context`/`agent` remain domain crates. `app` has a valid built-in folder icon (`folder-app`).

### D2 — Persistence: SQLite through `rusqlite` (bundled)

One SQLite file per user data directory, one `Mutex<Connection>` per process, WAL and foreign keys enabled on open, schema created idempotently on open. Timestamps are Unix milliseconds (UTC). Multi-step writes use transactions.

Rationale: zero external service, ACID, easy backup, works identically for Desktop/TUI/server. Trade-off: single writer per process is sufficient for a local single-user workbench; API handlers must not hold the lock across await points.

### D3 — Application events

`Workbench::publish` fans out `wor_models::AppEvent` through `std::sync::mpsc`. Interfaces subscribe in-process; the HTTP transport will forward the same events as SSE in M3.

### D4 — Providers

`ProviderKind` is `Demo` or `OpenAiCompatible`. The Demo provider is deterministic and every output is prefixed/marked as demo data. The real adapter uses the OpenAI chat-completions protocol with streaming. The API key comes only from the environment (`WOR_API_KEY`) and is optional: local servers such as Ollama (`http://127.0.0.1:11434/v1`) need no key. Keys are never stored in SQLite or the repository.

### D5 — HTTP transport and Web

`axum` 0.8 on `tokio`, exposing REST endpoints plus SSE for streaming, implemented in `apps/server` (lib for testable routing + bin). The SvelteKit app uses `adapter-static` as a single-page app served by the same axum process in production; Vite proxies `/api` to `127.0.0.1:8787` in development. SvelteKit keeps presentation only and calls the Rust API.

### D6 — Native Desktop

`eframe`/`egui` 0.38 in `apps/desktop`, using the shared `Workbench` in-process. The 0.38 API exposes `App::ui(&mut Ui)` and unified `Panel::left/top/...`; the implementation follows that API. No webview and no duplicated UI logic.

Rationale: pure Rust, fast iteration, no Node/webview runtime dependency. Trade-off: immediate-mode UI has weaker native accessibility than a platform toolkit; acceptable for the MVP.

### D7 — TUI

`ratatui` 0.30 + `crossterm` in `crates/cli`. M4 adds an interactive workbench mode while keeping the existing non-interactive calc commands available.

### D8 — Data location

The application database will resolve from `WOR_DB_PATH`, otherwise from a per-user data directory; tests use temporary files or `Workbench::in_memory()`. This keeps Desktop, TUI, and server pointed at the same data when configured identically.

## Progress log

Append short entries when milestones start or finish. Include date, milestone, implementation summary, checks actually run, and the next action.

### 2026-12-02 — M0 DONE

- Audited manifests, crate stubs, CLI/desktop entry points, toolchain, and icon mappings.
- Recorded technology and dependency decisions (D1–D8).
- Added `exclude = ["apps/web"]` to the workspace manifest and added the `app` crate section to `crates/README.md` and the root README.
- Checks: `cargo metadata --no-deps`, installed Material Icon Theme mapping inspection, `bun --version`, `node --version`.

### 2026-12-02 — M1 DONE

- `wor-models`: typed IDs, Agent, Conversation, Message/Role, ProviderKind/Config, AppSettings, AppEvent (serde).
- `wor-app`: `Workbench` with SQLite persistence (agents/conversations/messages/settings), validation, transactions, cascade deletes, event fan-out, and error type.
- Tests cover CRUD, validation failures, not-found paths, cascade deletion, message ordering, settings defaults/URL validation, event publication, and persistence across reopen.
- Checks: `cargo test -p wor-models -p wor-app` (13 passed), `cargo test --workspace` (all passed), `cargo check --workspace`, `rustfmt --check` on the new files.
- Next: M2 provider abstraction and Demo Provider.

### 2026-12-02 — M2 IN_PROGRESS

- Added `wor-app::provider`: `ChatProvider` trait, `ChatRequest`/`ChatMessage`, `ProviderEvent`, `ProviderError`, deterministic `DemoProvider` (`[demo]` prefix), and `OpenAiProvider` with streaming SSE parsing.
- Added `create_provider` configuration path: Demo by default; OpenAI-compatible requires base URL, model, and `WOR_API_KEY` from the environment (never stored).
- Added `Workbench::run_agent`: validates agent/conversation ownership, assembles instructions + history, streams `AssistantDelta` events, persists the assistant reply, and maps provider failures to `AppError::Provider`.
- Checks: `cargo test -p wor-app -p wor-models` (20 passed), `cargo test --workspace` (exit 0), `cargo check --workspace`.
- Remaining: tool definitions/policy integration, permission-decision tests, and live-provider verification when credentials are available.
- Next: implement `wor-security` policy + `wor-command` tool registry and wire explicit allow checks into execution.

### 2026-12-02 — M2 DONE

- Implemented deny-by-default `wor-security::ToolPolicy` and the `wor-command::ToolRegistry`/`ToolDefinition` metadata layer with tests.
- Added `Workbench::authorized_tools` and `Workbench::execute_tool`: unknown tools fail before execution, denied tools never reach the executor, allowed tools run once.
- Checks: `cargo test -p wor-security -p wor-command -p wor-app -p wor-models` (28 passed), `cargo test --workspace` (exit 0).
- Limitation: live OpenAI-compatible call not verified (no credentials).
- Next: M3 HTTP API and SSE transport in `apps/server`.

### 2026-12-02 — M3 DONE

- Added `apps/server` (`wor-server`): axum router with health/readiness, agents/conversations/messages/settings CRUD, provider run endpoint, and per-conversation SSE.
- Made `WOR_API_KEY` optional so local OpenAI-compatible servers (Ollama) work without credentials; remote keys still come only from the environment.
- Added six HTTP integration tests (tower `oneshot`) plus the SSE event-filter unit test.
- Live verification: Ollama `lfm3:1.7b` through `POST /api/conversations/{id}/run` returned exactly `OLLAMA_OK`; the SSE run produced 7 `assistant_delta` events plus `message_appended`.
- Checks: `cargo test -p wor-app -p wor-server` (22 + 6 passed), live Ollama run, live SSE run, `rustfmt --check` on the server and provider files.
- Next: M4 interactive TUI.

### 2026-12-02 — M4 DONE

- Added an interactive ratatui/crossterm TUI under `crates/cli/src/tui`: agents/conversations/chat panes, inline create flows, message input, background runs, streamed deltas, provider toggle (Demo ↔ local Ollama defaults), and Esc cancellation.
- Added `Workbench::run_agent_cancellable` with a test proving cancellation stores no assistant reply.
- Checks: `cargo test -p wor-cli` (22 passed, including a `TestBackend` render), `cargo test -p wor-app` (23 passed), real-console launch smoke test (`tui_alive_after_3s=True`).
- Limitation: the TUI was not driven by an automated pseudo-terminal; key handling is covered by state tests and the render test.
- Next: M5 native desktop.

### 2026-12-02 — M5 DONE

- Replaced the desktop placeholder with an eframe/egui application using the shared `Workbench`: provider bar, agent list/create, conversation list/create, chat, streaming deltas, cancellation, loading/empty/error status, and persisted history.
- Adapted to the egui 0.38 API (`App::ui` and `Panel::show(ui)`).
- Checks: `cargo test -p wor-desktop` (6 passed), `cargo build -p wor-desktop`, native-window launch smoke test (`desktop_alive_after_4s=True`).
- Limitation: no UI automation; behavior is covered by state tests and the shared service tests.
- Next: M6 SvelteKit Web application.

### 2026-12-02 — M6 DONE

- Scaffolded `apps/web` with SvelteKit 3.2, Svelte 5, TypeScript, Bun, Prettier, Vitest, and `adapter-static` (`fallback: 'index.html'`).
- Implemented the typed API client, SSE handling, responsive workspace shell, agent/conversation management, chat with streamed assistant deltas, provider settings, and loading/empty/error states.
- Added Vite `/api` proxy and axum SPA serving (`WOR_WEB_DIR`, defaults to `apps/web/build`), with a server test proving API routes are not shadowed.
- Checks: `bun run check` (0 errors), `bun run test` (8 passed), `bun run build`, `cargo test -p wor-server` (7 passed incl. SPA fallback).
- Live browser verification with agent-browser: Demo chat produced `[demo] Received: hello from web`, reload kept history, and switching to Ollama `lfm3:1.7b` produced `WEB_OLLAMA_OK`.
- Next: M7 cross-interface integration and hardening.

### 2026-12-02 — M7 DONE

- Cross-instance test: three `Workbench` handles share one SQLite file; writes from one are visible in the others.
- Live cross-interface audit: data created through the API was opened by both TUI and Desktop on the same `WOR_DB_PATH`; after a server restart the same IDs and message remained; Demo run succeeded.
- Provider error path: unreachable OpenAI-compatible endpoint returned HTTP 502 with `kind: "provider"`.
- Hardening: `cargo fmt --all` applied (the previously failing calc/cli formatting is fixed); Prettier normalized the Web app; non-loopback binds now print an unauthenticated-API warning; key handling re-reviewed (env only, never stored/logged).
- Checks: `cargo fmt --all --check`, `cargo test --workspace` (exit 0), `cargo check --workspace`, `bun run lint`, `bun run check` (0 errors), `bun run test` (8), `bun run build`, and builds for server/TUI/Desktop.
- Next: M8 documentation and handoff.

### 2026-12-02 — M8 DONE

- Documented Requirements (Rust 1.95, Bun 1.4), Architecture (`models ← app ← interfaces`), Configuration (`WOR_DB_PATH`, `WOR_ADDR`, `WOR_WEB_DIR`, `WOR_API_KEY`), all interface commands, provider/Ollama setup, and the unauthenticated-loopback warning.
- Replaced the scaffold Web README with project-specific development/build/test instructions and added the shared-layer ownership rules to `crates/README.md`.
- Recorded the scope boundary: the Workbench roadmap is M0–M8; the other domain crates are separate future work.
- Closed end-to-end tool calling: provider tool specs + streamed `tool_calls`, `Workbench::run_agent_with_tools` with policy checks and bounded loop, unit tests for allow/deny, and a live Ollama `echo` run returning `OLLAMA_TOOL_OK`. The server exposes the `echo` tool only when `WOR_ALLOW_ECHO_TOOL=1`.
- Final sweep: `cargo fmt --all --check`, `cargo test --workspace`, `cargo check --workspace`, `bun run lint/check/test/build`, and server/TUI/Desktop builds pass; live checks cover Demo/Ollama, SSE, tool calls, persistence/restart, and provider errors.

## Blockers and deferred work

Record only concrete blockers that prevent a milestone. Include what was attempted, the observed error/evidence, whether a workaround exists, and what will unblock it.

- **None for M0–M8.** The previously deferred model-initiated tool calls are now implemented: `ChatRequest` carries tool specs, the OpenAI-compatible adapter parses streamed `tool_calls`, `Workbench::run_agent_with_tools` enforces the deny-by-default policy and loops results back, and a live Ollama `lfm3:1.7b` run with the `echo` tool returned `OLLAMA_TOOL_OK`.
- **Out of scope:** `agent`, `auto`, `context`, `scripts`, and `astro` are separate domain crates and remain scaffolds by design (see Scope boundary).

## Production hardening (post-M8)

Status: **IN_PROGRESS/P0**. The workbench milestones are complete, but
"production-ready, enterprise-grade" is a higher bar than the M0–M8 MVP.

Landed:

- Versioned, transactional SQLite migrations (`schema_migrations`) with a busy
  timeout; verified by apply-once and reopen tests.
- Validated server configuration from the environment; non-loopback binds
  require `WOR_API_TOKEN` and tokens shorter than 16 characters are rejected.
- Optional bearer-token auth for `/api/*` (constant-time compare, health exempt),
  2 MiB body limit, security headers (nosniff, frame deny, referrer policy, CSP),
  and graceful shutdown.
- CI workflow: fmt, clippy with `-D warnings`, workspace tests, Web lint/check/
  test/build.
- Release pipeline (`.github/workflows/release.yml`): on `v*` tags builds release
  binaries, the SvelteKit app, a portable Windows zip, an Inno Setup installer,
  and SHA-256 checksums, then publishes a GitHub Release. Bundled launcher is
  `packaging/start-wor.ps1`; installer script is `installer/wor.iss`.
- Operations/security documentation in `docs/production.md` and README.

Remaining P1 (tracked in `docs/production.md`): structured tracing/request IDs,
metrics and audit logs, rate limiting, backup/restore tooling, Web/Destkop/TUI
accessibility and automated UI tests, CSP nonces/hashes, packaging/signing,
SBOM and dependency/license policy. Do not claim enterprise readiness until
these are implemented and verified.
