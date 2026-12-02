---
name: documentation
description: Use when creating or updating README files, Rustdoc, architecture notes, usage guides, or other WOR documentation.
---

# Documentation

## Goal

Keep documentation accurate, discoverable, and consistent with the code that exists today.

## Workflow

1. Read the root `AGENTS.md` and inspect the relevant source, manifests, tests, and existing documentation before writing.
2. Identify the intended reader and the correct documentation home:
   - root `README.md`: project overview, prerequisites, setup, build/run/test commands, current status, and workspace map;
   - `crates/README.md`: crate responsibilities, boundaries, directory rules, and Material Icon Theme associations;
   - crate-level README or Rustdoc: APIs, examples, algorithms, behavior, and implementation details;
   - focused `docs/` document: cross-crate design decisions or longer guides.
3. Describe only behavior supported by current code or verified command output. Label placeholders, incomplete functionality, assumptions, and platform limitations explicitly.
4. Verify every command against the current Cargo manifests and entry points. Verify file paths, crate/package names, links, headings, and examples.
5. Update documentation in the same change as the source, API, command, crate boundary, or capability it describes.
6. Prefer concise instructions and runnable examples. Avoid duplicating detailed content across multiple documents; link to the canonical source instead.
7. Review the rendered Markdown structure and complete diff for stale statements or unrelated edits.

## Required update triggers

- Change to installation, prerequisites, build, run, test, or formatting workflow: update the root README.
- Add, remove, rename, or repurpose a crate: update `crates/README.md` and the root workspace map as applicable.
- Public API or observable behavior change: update Rustdoc and focused usage documentation.
- New architecture rule or durable repository convention: update `AGENTS.md` or the relevant canonical architecture document; do not bury repository-wide rules in a one-off page.

## Reporting

State which documentation files changed and what sources were used to verify their accuracy. Do not claim that examples or commands were executed unless they actually were.
