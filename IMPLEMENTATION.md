# WOR Product Implementation State

This file is the persistent execution state for building the WOR application. It is not a proposal or a list of ideas. The coding agent must execute the milestones in order and maintain this file as work progresses.

## Product goal

Build WOR as one AI Agent Workbench with three usable interfaces:

- **Desktop:** a native Rust desktop application.
- **TUI:** an interactive terminal application.
- **Web:** a SvelteKit application.

All interfaces must use the same Rust application services, domain behavior, agent runtime, provider integration, and persisted data. Do not implement three independent products or duplicate business logic in the UI layers.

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

- **Overall status:** NOT_STARTED
- **Current milestone:** M0 — Repository audit and technical decisions
- **Last completed milestone:** None
- **Next action:** Inspect the current workspace, crates, applications, dependencies, and entry points; record implementation decisions and proceed directly to M1.
- **Last updated:** 2026-12-02
- **Active blockers:** None known

## Milestones

### M0 — Repository audit and technical decisions

**Status:** NOT_STARTED

- [ ] Inspect all workspace manifests, source trees, existing tests, and current application entry points.
- [ ] Identify which existing crates already own agent, context, model, command, security, and shared application responsibilities.
- [ ] Inspect the current desktop and CLI implementation before choosing UI frameworks or replacing anything.
- [ ] Decide and record the concrete dependency direction and how all three interfaces will call the same Rust application services.
- [ ] Select compatible implementation technologies for native Desktop, TUI, Web, persistence, provider integration, and Web streaming. Make these decisions independently; do not ask the user to choose.
- [ ] Check the Cargo workspace layout for the SvelteKit app and configure workspace membership/exclusions correctly.
- [ ] Record concise decisions and rationale in this file, then start M1 in the same work session.

**Exit criteria:** Repository facts and technology decisions are recorded with evidence from the actual code and manifests. This milestone must not end with an architecture proposal only.

### M1 — Shared application foundation

**Status:** NOT_STARTED

- [ ] Define the shared domain models and application contracts needed by every interface.
- [ ] Implement cohesive application services for agent, conversation, message, provider settings, and application settings.
- [ ] Implement persistent storage for agents, conversations, messages, and settings.
- [ ] Ensure data survives application restarts.
- [ ] Implement consistent error types, validation, and application events.
- [ ] Add unit and integration tests for persistence, validation, and service behavior.

**Exit criteria:** Shared Rust services can create, read, update, and delete core records; tests prove persistence and service behavior. UI-specific code does not own domain logic.

### M2 — Model providers and agent execution

**Status:** NOT_STARTED

- [ ] Define a provider abstraction independent of UI and vendor-specific APIs.
- [ ] Implement a deterministic Demo Provider that works without credentials and is clearly identified as demo output.
- [ ] Implement at least one real API provider using configuration/environment variables; never commit API keys.
- [ ] Support provider/model selection and useful connection/configuration errors.
- [ ] Implement agent instructions, conversation context assembly, request execution, cancellation where practical, and streaming where supported.
- [ ] Integrate tool definitions/execution with the existing command and security responsibilities; require explicit policy checks before executing tools.
- [ ] Add tests for provider behavior, errors, streaming/event mapping, and tool permission decisions.

**Exit criteria:** A conversation can be executed through the shared Rust services with Demo Provider and at least one real provider adapter. Demo output must never be represented as real model output.

### M3 — Shared application interface and Web transport

**Status:** NOT_STARTED

- [ ] Finalize the application-service API used by Desktop, TUI, and Web.
- [ ] Implement a local backend/API boundary for the Web app without moving agent logic into TypeScript.
- [ ] Support creating and listing agents and conversations, retrieving messages, sending messages, and receiving streamed response events.
- [ ] Add request validation, error responses, lifecycle handling, and a health/readiness endpoint.
- [ ] Add API and service integration tests.

**Exit criteria:** A client can drive the same application services through the API, including receiving a model response stream. No duplicate business logic exists in the API layer.

### M4 — Interactive TUI

**Status:** NOT_STARTED

- [ ] Turn the existing CLI package into an interactive TUI application.
- [ ] Implement navigation between agents and conversations.
- [ ] Implement message history, input editing/submission, and response streaming.
- [ ] Implement provider/settings access needed for the MVP.
- [ ] Implement keyboard navigation, loading, empty, error, and cancellation states.
- [ ] Add tests for state transitions and the non-visual application logic.

**Exit criteria:** The TUI launches, can create/select an agent and conversation, send a message through the shared Rust services, display the response, and reload persisted history.

### M5 — Native Desktop application

**Status:** NOT_STARTED

- [ ] Replace the desktop placeholder with a working native Rust desktop application.
- [ ] Implement application window, navigation, agent management, conversation list, chat, and settings.
- [ ] Connect UI actions to the shared Rust application services.
- [ ] Implement response streaming and responsive loading/error/empty states.
- [ ] Ensure data is shared with the TUI and Web through the same persistence and service contracts.
- [ ] Add tests for the desktop integration boundary where practical.

**Exit criteria:** Desktop launches as a real native application and can create/select an agent, converse through the shared services, and reopen persisted history.

### M6 — SvelteKit Web application

**Status:** NOT_STARTED

- [ ] Create the Web app under `apps/web` using SvelteKit.
- [ ] Implement a clean, responsive application shell and navigation.
- [ ] Implement workspace/dashboard, agent management, conversations, chat, and settings.
- [ ] Connect to the Rust API; keep provider, agent, tool, and persistence logic in Rust.
- [ ] Display streamed responses and correct loading, empty, validation, and error states.
- [ ] Add appropriate Web tests and a documented development command.

**Exit criteria:** Web starts locally, connects to the Rust backend, can create/select an agent and conversation, send a message, display the response, and reload persisted history.

### M7 — Cross-interface integration and hardening

**Status:** NOT_STARTED

- [ ] Verify Desktop, TUI, and Web use the same application services and data.
- [ ] Verify an agent/conversation created in one interface is visible in the others.
- [ ] Verify provider configuration, Demo Provider, and real provider error paths.
- [ ] Verify streaming, cancellation, persistence, and restart behavior.
- [ ] Run formatting, focused tests, workspace checks/tests, and each app's build/run commands.
- [ ] Fix failures caused by the implementation; do not hide or weaken tests to obtain a pass.
- [ ] Review security boundaries for tool execution and secret handling.

**Exit criteria:** The cross-interface MVP workflows work and the relevant checks pass. Any unavailable environment-dependent verification is explicitly documented with evidence.

### M8 — Documentation and handoff

**Status:** NOT_STARTED

- [ ] Update root README with verified setup, build, run, and test commands for all three interfaces.
- [ ] Document provider configuration and safe API-key setup.
- [ ] Document architecture and the ownership of shared services versus UI layers.
- [ ] Remove obsolete placeholder instructions and clearly label remaining limitations.
- [ ] Verify documentation against actual manifests, commands, and behavior.
- [ ] Update this state file with final status and remaining work.

**Exit criteria:** A developer can clone the repository, configure the required environment, run each interface, and understand what is implemented versus still planned.

## Technical decisions

Record decisions made during M0 here. Include the selected option, why it fits the existing repository, and any meaningful trade-off. Do not record guesses as facts.

_No decisions recorded yet._

## Progress log

Append short entries when milestones start or finish. Include date, milestone, implementation summary, checks actually run, and the next action.

_No implementation work recorded yet._

## Blockers and deferred work

Record only concrete blockers that prevent a milestone. Include what was attempted, the observed error/evidence, whether a workaround exists, and what will unblock it.

_None recorded._
