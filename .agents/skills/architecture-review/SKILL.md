---
name: architecture-review
description: Use when evaluating WOR crate boundaries, dependency direction, module ownership, proposed abstractions, or significant structural changes.
---

# Architecture Review

## Goal

Evaluate whether responsibilities and dependencies are placed correctly, while avoiding unnecessary layers and refactoring.

## Review workflow

1. Read the root `AGENTS.md`, `crates/README.md`, workspace manifest, and relevant package manifests.
2. Trace the actual implementation: entry points, callers, data flow, public APIs, and dependencies. Do not judge the design from directory names alone.
3. Map each responsibility to its current owner. Identify duplicated logic, misplaced application concerns, oversized catch-all modules, and unclear boundaries.
4. Check dependency direction and cycles. Prefer application packages depending on reusable libraries, not reusable libraries depending on a specific application.
5. Before recommending a new crate, apply the standalone crate rule in `AGENTS.md`: a semantically appropriate built-in Material Icon Theme association is mandatory. Otherwise recommend an existing owner or defer the split.
6. Evaluate whether an abstraction solves a demonstrated problem. Consider the cost of extra crates, traits, interfaces, indirection, configuration, and dependency edges.
7. Separate confirmed findings from hypotheses. Cite concrete files, symbols, and dependency paths for each finding.
8. Recommend the smallest structural change that resolves the problem. Do not turn a focused review into a broad rewrite.

## Review output

Organize findings by severity and include:
- location (file, module, crate, or dependency edge);
- observed behavior or structure;
- why it is a problem, including practical impact;
- recommended correction; and
- evidence or uncertainty.

If no material issue is found, state that explicitly and list any remaining risks or questions. Do not invent problems merely to produce findings.
