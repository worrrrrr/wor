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
| `wor-cli` | Runs a basic placeholder entry point |
| `wor-desktop` | Runs a basic placeholder entry point; not a complete desktop UI |
| `wor-calc` | Initial expression parser, evaluator, differentiation, and polynomial equation solver |
| `wor-astro` | Scaffold only; astronomy functionality is not implemented yet |
| Other library crates | Workspace scaffolds; implementation is in progress |

A component being present in the workspace does not mean its planned functionality is complete. Check its source code, tests, and crate documentation for the current implementation.

## Requirements

- Git
- Rust **1.85.0 or newer** (Rust 2024 Edition)
- Cargo (installed with Rust)

Install Rust using the official instructions: <https://www.rust-lang.org/tools/install>.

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

Run the desktop package:

```sh
cargo run -p wor-desktop
```

**Current limitation:** the CLI and desktop entry points are currently placeholders that print a message. The desktop package is not yet a graphical desktop application, and the CLI does not yet provide a full command set. The repository root is a virtual Cargo workspace and does not define an executable.

To run a package's tests:

```sh
cargo test -p wor-calc
```

To run all workspace tests:

```sh
cargo test --workspace
```

## Development commands

Run from the repository root:

| Command | Purpose |
| --- | --- |
| `cargo check --workspace` | Check the workspace for compilation errors without producing final binaries |
| `cargo build --workspace` | Build all workspace packages |
| `cargo test --workspace` | Run all workspace tests |
| `cargo fmt --all -- --check` | Check Rust formatting |
| `cargo fmt --all` | Format Rust source files |
| `cargo run -p wor-cli` | Run the CLI binary |
| `cargo run -p wor-desktop` | Run the desktop package entry point |

When changing a crate, run its focused tests first, then run the workspace checks before submitting the change.

## Workspace structure

```text
wor/
├── .agents/
│   └── skills/         # Task-specific agent workflows
├── AGENTS.md          # Repository-wide instructions for coding agents
├── apps/
│   └── desktop/       # Desktop application package
├── crates/
│   ├── agent/          # AI agents and orchestration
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
