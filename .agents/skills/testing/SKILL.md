---
name: testing
description: Use when adding tests, diagnosing test failures, selecting verification commands, or validating a Rust change in WOR.
---

# Testing

## Goal

Produce evidence that the changed behavior works and report the limits of that evidence accurately.

## Workflow

1. Read the root `AGENTS.md` and inspect the affected code, existing tests, and package `Cargo.toml`.
2. Identify the behavior under test and its observable contract. Prefer testing public behavior over private implementation details.
3. Cover normal behavior, boundary conditions, invalid input, and relevant error paths. Keep tests deterministic and independent of network access, wall-clock timing, or machine-specific state unless the feature explicitly requires them.
4. Reuse existing test conventions and fixtures. Avoid adding test-only dependencies without a clear need.
5. Run the narrowest useful test first, using the exact package name from Cargo metadata or its manifest.
6. Expand verification according to scope: package tests, `cargo check --workspace`, `cargo test --workspace`, and formatting checks as appropriate.
7. When a test fails, inspect the failure and distinguish a regression from an environment, configuration, or pre-existing failure. Do not weaken assertions merely to get a green result.
8. Review the diff and ensure the tests would fail for the defect they are intended to catch.

## Reporting

For every verification command, report:
- the exact command;
- whether it completed;
- pass/fail status and relevant failure details; and
- any checks skipped, including the reason.

Never state that tests pass based on code inspection alone. Do not hide flaky, ignored, filtered, or environment-dependent tests.
