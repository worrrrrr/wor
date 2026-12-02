---
name: rust-development
description: Use when implementing, modifying, or refactoring Rust code in an existing WOR crate or application.
---

# Rust Development

## Goal

Make a focused, maintainable Rust change that follows the owning package's existing design and can be verified.

## Workflow

1. Read the repository's `AGENTS.md` and any nearer instructions.
2. Inspect the target package's `Cargo.toml`, source modules, tests, and call sites. Identify the public API and dependency constraints affected by the change.
3. Trace the behavior before editing. Reuse existing types, error patterns, and utilities where appropriate; do not assume an API or capability exists without locating it.
4. Implement the smallest cohesive change. Keep ownership, lifetimes, error propagation, and async boundaries explicit.
5. Handle invalid input and failure paths deliberately. Do not replace meaningful errors with `unwrap`, `expect`, empty defaults, or ignored results in production paths.
6. Add or update tests for the changed behavior, including boundary cases and expected failures.
7. Update Rustdoc or nearby documentation when public behavior, contracts, or examples change.
8. Review the full diff and remove unrelated changes.

## Design constraints

- Follow the workspace's actual Rust edition, MSRV, lint settings, and dependency conventions as declared in the manifests.
- Prefer standard library and existing dependencies before adding a crate.
- Keep domain logic in its owning library crate; keep UI, CLI, and application entry points thin.
- Avoid premature traits, generic frameworks, duplicated logic, global mutable state, and unnecessary refactoring.
- Preserve compatibility where practical. Call out intentional breaking API changes.

## Verification

Run the formatter/checks and the most focused relevant tests first. Use the exact package name from its `Cargo.toml`; run workspace checks or tests when the scope warrants them.

In the handoff, list the commands actually run and their results. Explicitly identify checks that could not be run.
