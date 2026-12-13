# WOR

WOR is a Rust workspace for building composable tools, engines, and applications. Its functionality is organized into reusable crates, with command-line and desktop application entry points.

> **Development status:** WOR is under active development. The workspace structure and initial crates exist, but not every component is implemented or ready for production use. The commands below describe the current development setup, not a promise that every planned feature is available.

## Contents

- [Project status](#project-status)
- [Requirements](#requirements)
- [Get the source](#get-the-source)
- [Build and run](#build-and-run)
- [Development commands](#development-commands)
- [Workspace structure](#workspace-structure)
- [Crates](#crates)
- [Implementation roadmap](#implementation-roadmap)
- [Documentation](#documentation)
- [Keeping this README up to date](#keeping-this-readme-up-to-date)

## Project status

| Component | Current state |
| --- | --- |
| Rust workspace | Set up |
| `wor-cli` | Calc commands plus an interactive ratatui workbench (`wor-cli tui`) and a read-only tool-calling agent (`wor-cli agent ask`) |
| `wor-server` | Local HTTP API (axum) with SSE streams, agents/conversations/messages/settings, and Demo/Ollama provider execution |
| `wor-web` | SvelteKit Web workbench (`apps/web`) using the Rust API; built SPA served by `wor-server` |
| `wor-desktop` | Native eframe/egui workbench: agent/conversation/chat UI, streaming, cancellation, and shared persistence |
| `wor-calc` | Initial expression parser, evaluator, differentiation, and polynomial equation solver |
| `wor-astro` | Scaffold only; astronomy functionality is not implemented yet |
| `wor-app` / `wor-models` | Shared application services: SQLite persistence, validation, events, and domain models with tests |
| `wor-security` / `wor-command` | Deny-by-default tool policy and tool registry with tests |
| Other library crates | Workspace scaffolds; implementation is in progress |

A component being present in the workspace does not mean its planned functionality is complete. Check its source code, tests, and crate documentation for the current implementation.

## Architecture

Every interface calls the same Rust application services; no UI owns business logic:

```text
crates/models  ←  crates/app  ←  { crates/cli (TUI), apps/desktop, apps/server }
                                        apps/web → apps/server (/api + SSE)
```

- `crates/models` — data-only domain types, IDs, settings, and application events.
- `crates/app` — `Workbench` use cases, validation, SQLite persistence, provider adapters, and deny-by-default tool authorization.
- `crates/cli` / `apps/desktop` — in-process UIs over `Workbench`.
- `apps/server` — axum REST/SSE transport; `apps/web` is a SvelteKit client that only calls `/api`.

Provider calls, persistence, and validation therefore behave identically in the TUI, Desktop, and Web, and data is shared through one SQLite file.

## Requirements

- Git
- Rust **1.95.0 or newer** (edition 2024; the desktop stack requires 1.95)
- Cargo (installed with Rust)
- **Bun 1.4 or newer** for the SvelteKit Web app

Install Rust using the official instructions: <https://www.rust-lang.org/tools/install>. Install Bun from <https://bun.sh>. The native Desktop, TUI, and HTTP server do not need Node or a browser runtime.

Check your installation:

```sh
rustc --version
cargo --version
```

Both commands should print a version. If either command is not found, finish the Rust installation and reopen your terminal.

## Get the source

Clone the repository and enter its directory:

```sh
git clone https://github.com/worrrrrr/wor.git
cd wor
```

If you already have the repository:

```sh
git pull
```

## Install a release

Prebuilt Windows artifacts are published on
[GitHub Releases](https://github.com/worrrrrr/wor/releases/latest):

- `WOR-Setup.exe` — Windows x64 installer (Desktop, TUI, server, Web build)
- `wor-windows-x64.zip` — portable bundle with `start-wor.ps1`
- `SHA256SUMS.txt` — checksums

Tags matching `v*` trigger `.github/workflows/release.yml`, which builds the
SvelteKit app, the Rust release binaries, the portable zip, and the installer.
See [docs/releases.md](docs/releases.md).

## Build and run

Run these commands from the repository root, where the top-level `Cargo.toml` is located.

Build every workspace package:

```sh
cargo build --workspace
```

Run the CLI binary:

```sh
cargo run -p wor-cli
```

The CLI currently exposes the implemented `wor-calc` operations:

```sh
cargo run -p wor-cli -- eval "2 + 3 * x^2" x=2
cargo run -p wor-cli -- diff "x^3 + 2*x" x
cargo run -p wor-cli -- solve "x^2 - 5*x + 6 = 0" x
```

Quote expressions that contain spaces. Usage errors exit with status 2 and calculation errors with status 1.

Ask the agent core one question over an OpenAI-compatible endpoint:

```sh
export WOR_API_KEY=...            # required
cargo run -p wor-cli -- agent ask "what is in README.md?"
cargo run -p wor-cli -- agent ask "summarise the plan" --model deepseek-flash --max-steps 4
```

The agent uses `WOR_BASE_URL` (default `https://api.deepseek.com/v1`) and
`WOR_MODEL` (default `deepseek-flash`); `--base-url` and `--model` override
them. Its only tools are `read_file`, `list_dir`, and `now`, confined to the
directory it runs in. A missing `WOR_API_KEY` prints one line and exits 1.

Launch the interactive terminal workbench:

```sh
cargo run -p wor-cli -- tui
```

Keys: `Tab` changes focus, `Up`/`Down` select, `a` creates an agent, `c` creates a conversation, `i` writes a message, `p` toggles the provider (defaults to local Ollama `lfm3:1.7b`), `Esc` cancels, `q` quits. History is stored in `WOR_DB_PATH` (default `wor.sqlite3`).

Run the desktop package:

```sh
cargo run -p wor-desktop
```

Run the local HTTP API used by the Web interface:

```sh
cargo run -p wor-server
```

It listens on `127.0.0.1:8787` by default. Override with `WOR_ADDR`, and point `WOR_DB_PATH` at the shared SQLite file. The API includes `/api/health`, agent/conversation/message/settings routes, and per-conversation SSE at `/api/conversations/{id}/events`.

To use a local Ollama model without credentials, store OpenAI-compatible settings:

```sh
curl -X PUT http://127.0.0.1:8787/api/settings -H "content-type: application/json" -d '{"provider":{"kind":"open_ai_compatible","base_url":"http://127.0.0.1:11434/v1","model":"lfm3:1.7b"}}'
```

Remote endpoints read `WOR_API_KEY` from the environment; keys are never stored in the database.

Run the SvelteKit Web app in development (Vite proxies `/api` to the Rust server):

```sh
cd apps/web
bun install
bun run dev
```

Build the Web app and serve it from the Rust server:

```sh
cd apps/web
bun run build
cd ../..
cargo run -p wor-server
```

The server serves `apps/web/build` when present, or the directory named by `WOR_WEB_DIR`. The API stays at `/api/*`.

## Configuration

| Variable | Default | Purpose |
| --- | --- | --- |
| `WOR_DB_PATH` | `wor.sqlite3` | SQLite file shared by the TUI, Desktop, and server |
| `WOR_ADDR` | `127.0.0.1:8787` | HTTP server bind address |
| `WOR_WEB_DIR` | `apps/web/build` when present | Built SPA directory served by the server |
| `WOR_API_TOKEN` | unset | Bearer token for `/api/*`; required when binding a non-loopback address |
| `WOR_API_KEY` | unset | Remote provider key, read only by the server; never stored or logged |
| `WOR_ALLOW_ECHO_TOOL` | unset | Set to `1` to expose the demo `echo` tool through the policy-checked tool loop |

Provider selection is stored through `/api/settings` (kind, base URL, model); the
default is the deterministic Demo provider. For a local Ollama model without
credentials:

```sh
curl -X PUT http://127.0.0.1:8787/api/settings -H "content-type: application/json" -d '{"provider":{"kind":"open_ai_compatible","base_url":"http://127.0.0.1:11434/v1","model":"lfm3:1.7b"}}'
```

The API binds loopback by default. Set `WOR_API_TOKEN` (at least 16
characters) to require `Authorization: Bearer <token>`; binding a non-loopback
address refuses to start without a token. Responses include baseline security
headers and JSON bodies are limited to 2 MiB. See [docs/production.md](docs/production.md).

**Current limitation:** the domain crates `agent`, `auto`, `context`, `scripts`,
and `astro` are outside this Workbench roadmap and remain scaffolds. The HTTP API
is local-only and unauthenticated. Model-initiated tool calls are implemented:
the OpenAI-compatible adapter streams `tool_calls`, the Workbench enforces the
deny-by-default policy, and the server exposes an `echo` tool only when
`WOR_ALLOW_ECHO_TOOL=1`.

To run a package's tests:

```sh
cargo test -p wor-calc
```

To run all workspace tests:

```sh
cargo test --workspace
```

To check and test the Web app:

```sh
cd apps/web
bun run lint
bun run check
bun run test
```

## Development commands

Run from the repository root:

| Command | Purpose |
| --- | --- |
| `cargo check --workspace` | Check the workspace for compilation errors without producing final binaries |
| `cargo build --workspace` | Build all Rust workspace packages |
| `cargo test --workspace` | Run all Rust workspace tests |
| `cargo fmt --all -- --check` | Check Rust formatting |
| `cargo fmt --all` | Format Rust source files |
| `cargo run -p wor-cli -- eval "2+2"` | Run a non-interactive calc command |
| `cargo run -p wor-cli -- agent ask "hi"` | Run one agent loop (requires `WOR_API_KEY`) |
| `cargo run -p wor-cli -- tui` | Launch the interactive terminal workbench |
| `cargo run -p wor-desktop` | Launch the native desktop workbench |
| `cargo run -p wor-server` | Launch the HTTP API and serve the built Web app |
| `cd apps/web && bun run dev` | Run the Web app with `/api` proxied to `127.0.0.1:8787` |
| `cd apps/web && bun run build` | Build the Web SPA into `apps/web/build` |

When changing a crate, run its focused tests first, then run the workspace checks before submitting the change.

## Workspace structure

```text
wor/
├── .agents/
│   └── skills/         # Task-specific agent workflows
├── AGENTS.md          # Repository-wide instructions for coding agents
├── apps/
│   ├── desktop/       # Desktop application package
│   ├── server/        # Local HTTP API for the Web interface
│   └── web/           # SvelteKit Web application (excluded from Cargo)
├── crates/
│   ├── agent/          # AI agents and orchestration
│   ├── app/            # Shared application services and persistence
│   ├── astro/          # Astronomy and astrodynamics
│   ├── auto/           # Automation and workflows
│   ├── calc/           # Mathematics and calculation
│   ├── cli/            # Command-line application
│   ├── command/        # Command definitions and execution
│   ├── context/        # Execution and agent context
│   ├── core/           # Shared foundations
│   ├── models/         # Shared data models and schemas
│   ├── scripts/        # Scripting support
│   ├── security/       # Permissions and security policies
│   └── README.md       # Crate architecture and folder/icon rules
├── Cargo.toml          # Virtual workspace configuration
└── Cargo.lock          # Locked dependency versions
```

The workspace uses Cargo's `crates/*` and `apps/*` members. Each crate has its own `Cargo.toml` and source directory.

## Crates

| Crate | Responsibility |
| --- | --- |
| `agent` | AI agents, planning, tool use, and orchestration |
| `app` | Shared application services, validation, events, and SQLite persistence used by every interface |
| `astro` | Astronomy and astrodynamics calculations |
| `auto` | Automation and workflow execution |
| `calc` | Mathematical expressions, calculations, and equation solving |
| `cli` | Terminal application and user-facing CLI |
| `command` | Command definitions, validation, and execution |
| `context` | Conversation, execution, and agent context |
| `core` | Shared low-level foundations and primitives |
| `models` | Shared data structures and schemas |
| `scripts` | Script execution and scripting support |
| `security` | Permission checks and security policies |
| `desktop` | Desktop application and UI integration (under `apps/desktop`) |

See [crates/README.md](crates/README.md) for the detailed responsibilities, architecture rules, and Material Icon Theme folder associations.

## Implementation roadmap

See [IMPLEMENTATION.md](IMPLEMENTATION.md) for the persistent Desktop, TUI, and Web implementation state, milestone acceptance criteria, and resume instructions. Coding agents must update this file as work progresses.

## Documentation

- [Agent instructions](AGENTS.md) — repository-wide rules for AI coding agents.
- [Agent Skills](.agents/skills/) — task-specific Rust development, crate development, testing, documentation, architecture review, and the project implementation workflow.
- [Crate architecture](crates/README.md) — responsibilities, boundaries, and rules for adding crates.
- Each crate's own source and tests — the authoritative reference for implemented behavior.
- This root README — installation, build, run, and workspace-level usage.

As a crate gains substantial functionality, document its specific API, examples, algorithms, and design decisions in crate-level documentation or a focused document under `docs/`. Do not document planned behavior as if it were already implemented.

## Keeping this README up to date

Update this file in the same change whenever a change affects how a developer installs, builds, runs, tests, or uses WOR.

At minimum, review these sections when applicable:

- **Requirements:** supported Rust version, system dependencies, or external tools change.
- **Get the source:** repository setup or initialization steps change.
- **Build and run:** a package, binary, feature flag, or run command is added, removed, or changed.
- **Development commands:** build, test, lint, or formatting workflow changes.
- **Project status:** a component becomes implemented, changes status, or is no longer maintained.
- **Workspace structure / Crates:** a crate or application is added, removed, renamed, or changes responsibility.
- **Documentation:** documentation locations or user-facing references change.

README accuracy rules:

1. Only list commands that match the current Cargo manifests and actual application entry points.
2. Clearly label placeholders, incomplete features, and known limitations.
3. Include a minimal working example when a public API becomes usable.
4. Keep installation and run instructions tested against the current repository state.
5. Do not claim a build, test, or platform is supported unless it has been verified.
6. Keep detailed implementation specifications in their relevant crate documentation; keep this file as the starting point for developers and users.
