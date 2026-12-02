# WOR — Agent Instructions

These instructions apply to the entire repository. Before changing a subdirectory, also check for a nearer `AGENTS.md`; more specific instructions may add to or narrow these rules.

## Project context

WOR is a Rust workspace containing reusable crates and application entry points. The workspace is under active development. Treat the code, Cargo manifests, tests, and current documentation as the source of truth. Do not describe planned functionality as implemented.

## Persistent product implementation state

For work on the WOR product roadmap or any multi-milestone product implementation:

- Read `IMPLEMENTATION.md` and the `project-implementation` Skill before making product changes.
- Treat `IMPLEMENTATION.md` as the persistent source of truth across sessions. Resume from its current milestone; do not restart completed work.
- Implement and verify each milestone before marking it complete. After completing one, continue to the next eligible milestone without asking for approval.
- Record concrete technical decisions, actual verification results, blockers, and the next exact action in `IMPLEMENTATION.md`.
- Never stop at a proposal or ask the user to decide routine technical details that can be resolved from repository evidence.
- If a session ends before the roadmap is complete, leave a precise resume point in `IMPLEMENTATION.md`. Do not claim the product is complete while required milestones remain.

## Required working method

1. Inspect the current working tree, relevant source files, Cargo manifests, and nearby documentation before changing anything.
2. Identify the owning crate or application. Prefer extending an existing responsibility over creating a new abstraction or package.
3. Read the relevant Skill in `.agents/skills/` before substantial work when one matches the task. Skills provide workflows; these repository instructions remain authoritative.
4. Make the smallest coherent change. Preserve established naming, API conventions, and dependency direction unless the task requires a deliberate change.
5. Review the complete diff for unintended edits, stale documentation, generated files, and unrelated refactoring.

## Architecture rules

- Reusable domain and engine logic belongs in an appropriate library crate under `crates/`.
- Application-specific startup, presentation, and platform integration belong in the relevant package under `apps/` or the existing application crate. Keep business logic out of UI and entry-point code.
- CLI and desktop packages should coordinate and present functionality, not become duplicate homes for domain logic.
- Keep crate responsibilities explicit. Avoid circular dependencies, catch-all modules, premature abstractions, and dependencies added only for convenience.
- Follow `crates/README.md` for crate boundaries, responsibilities, naming, and folder rules.

## Standalone crate rule — mandatory

Every standalone crate directory must have a semantically appropriate built-in folder association in Material Icon Theme's `specific` folder theme.

- Check the mapping documented in `crates/README.md`; verify the theme's built-in `folderNames` mapping when a proposed name is not already documented.
- Do not create custom icon associations, custom SVGs, VS Code settings, or arbitrary folder names to force an association.
- If no appropriate built-in association exists, do not create a standalone crate. Put the responsibility in a suitable existing crate or defer the crate until the structure is justified.
- When a crate is added, removed, renamed, or changes responsibility, update `crates/README.md` in the same change.

## Rust development

- Read the relevant `Cargo.toml` files before changing package metadata or dependencies. Follow the workspace's existing edition, MSRV, dependency, and feature conventions; do not guess them.
- Prefer clear types, explicit error handling, small cohesive functions, and idiomatic Rust.
- Avoid unnecessary dependencies, broad rewrites, hidden global state, and silent error suppression.
- Add or update tests for behavior changes, including relevant boundary and failure cases.
- Document public APIs when their behavior would not be clear from their names and types.

## Documentation rules

- Keep the root `README.md` accurate for setup, build, run, test commands, current capabilities, and workspace structure.
- Keep `crates/README.md` accurate for crate responsibilities and the Material Icon Theme rule.
- Put detailed API, algorithm, and design documentation near the owning crate or in a focused document under `docs/`.
- Update documentation in the same change as the behavior or structure it describes.
- Clearly distinguish implemented behavior, placeholders, limitations, and planned work.

## Verification and reporting

Choose checks proportional to the change. For Rust changes, normally run formatting checks, a focused check or test for the affected package, and workspace checks/tests when practical. For documentation-only changes, verify links, paths, package names, and commands against the repository.

Report the exact checks that were run and their outcomes. State clearly when a check was not run and why. Never claim that code compiled, tests passed, or a platform is supported without evidence from an actual check.

## Completion criteria

A change is complete only when:
- it fits the existing architecture and repository rules;
- relevant tests and documentation are updated;
- appropriate verification has been run, or unrun checks are explicitly reported;
- the final diff contains no unrelated changes; and
- the handoff summarizes what changed, what was verified, and any remaining limitation.
