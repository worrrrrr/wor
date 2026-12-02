---
name: project-implementation
description: Use when implementing the WOR product roadmap, building Desktop/TUI/Web interfaces, continuing a multi-step feature, or resuming work from IMPLEMENTATION.md.
---

# WOR Project Implementation

## Purpose

Execute the WOR product roadmap as a persistent, milestone-driven implementation. This Skill is an execution workflow, not a design-only exercise.

## Required inputs

Read, in this order:
1. Root `AGENTS.md`.
2. Root `IMPLEMENTATION.md`.
3. Current source, manifests, tests, and the package documentation for the active milestone.

## Execution loop

Repeat this loop until all milestones are complete or a real blocker prevents further dependent work:

1. Read the current state and select the first incomplete milestone whose dependencies are satisfied.
2. Set its status to `IN_PROGRESS` in `IMPLEMENTATION.md` before implementation.
3. Inspect the relevant implementation and determine the smallest concrete change that advances the milestone.
4. Write working code. Do not stop after proposing architecture, creating empty modules, defining unused types, or drawing UI mockups.
5. Add/update tests for the behavior being implemented.
6. Run the narrowest relevant tests and checks. Expand to broader checks when the milestone affects shared contracts or multiple applications.
7. Inspect the complete diff and verify that the milestone's exit criteria are satisfied.
8. Update its status and check its tasks only when there is implementation and verification evidence. Add a concise progress-log entry and set the next milestone/action.
9. Continue to the next eligible milestone in the same session without requesting approval.

## Autonomy rules

- Make ordinary technical decisions yourself after inspecting the repository, compatibility, and maintenance costs. Record material decisions and rationale in `IMPLEMENTATION.md`.
- Do not ask the user to choose frameworks, crate names, directory structure, libraries, or implementation details that can be resolved from repository evidence.
- Do not ask whether to continue after completing a milestone.
- If a required secret or external service is unavailable, implement and verify the Demo Provider or a safe local path, document the limitation, and continue independent work. Never invent credentials or claim a real-provider call succeeded.
- Respect the Material Icon Theme standalone crate rule. Prefer modules in existing crates when no valid built-in folder association exists.
- Keep the three interfaces thin. All agent behavior, provider integration, tool policy, persistence, and business rules belong in shared Rust services.
- Use SvelteKit for `apps/web`. Keep Web presentation in TypeScript and call the Rust API for business operations.
- Choose a native Rust Desktop technology and an interactive Rust TUI technology based on the repository and platform constraints. Record the reasons; do not ask the user to pick.
- Make the Web transport support streaming (for example, server-sent events or WebSocket) and choose the simplest robust option compatible with the implementation.

## State integrity

- `IMPLEMENTATION.md` is the source of truth for progress across sessions.
- Never infer completion from a plan, an empty file, generated scaffolding, or a successful compile alone.
- A feature is complete only when its acceptance behavior works and relevant tests/checks support that claim.
- Mark a milestone `BLOCKED` only when concrete evidence shows that work cannot proceed. Explain the blocker and continue independent milestones.
- Before stopping for any reason, record the current milestone, exact next action, commands run, results, and unresolved failures.
- Never reset completed milestones when resuming. Reconcile the state with the current Git history and working tree if they disagree.

## Session completion

If every milestone is complete, summarize the verified capabilities and checks. Otherwise, leave a precise handoff in `IMPLEMENTATION.md` and report the remaining milestones. Do not report the whole product as finished while any required interface or acceptance criterion remains incomplete.
