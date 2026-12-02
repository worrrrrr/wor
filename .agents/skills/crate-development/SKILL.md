---
name: crate-development
description: Use when proposing, creating, renaming, splitting, or restructuring a standalone Rust crate in the WOR workspace.
---

# Crate Development

## Goal

Keep the workspace modular without creating unnecessary or semantically misplaced crates.

## Workflow

1. Read the root `AGENTS.md` and `crates/README.md`.
2. Inspect the workspace `Cargo.toml`, the existing crate manifests, and current module responsibilities.
3. Locate the existing owner of the proposed responsibility. Explain why extending that crate is insufficient before proposing a new crate.
4. Check the proposed directory name against the built-in Material Icon Theme `specific` folder associations. Use the mappings recorded in `crates/README.md`; verify the theme's built-in `folderNames` mapping when needed. Do not infer an icon mapping from a folder name.
5. Apply the mandatory rule: if there is no semantically appropriate built-in association, do not create a standalone crate. Place the responsibility in a suitable existing crate or defer it.
6. Define one clear responsibility and its public boundary. Identify consumers and keep dependencies directed to avoid cycles.
7. Add the crate using the workspace's existing package naming, manifest, source, test, and dependency conventions.
8. Update `crates/README.md` with the directory, exact icon association, and responsibility. Update the root README when the visible workspace structure or developer commands change.
9. Check package discovery, dependency direction, and the complete diff.

## Do not

- Create placeholder crates solely for speculative future layers.
- Split a crate only to make the directory tree look more modular.
- Use generic names such as `runtime`, `registry`, `file`, `network`, or `system` as standalone crates unless the mandatory semantic icon rule is satisfied.
- Add custom icon mappings, custom assets, or editor configuration to bypass the rule.
- Move code across crate boundaries without tracing imports and consumers.

## Verification and handoff

Run the relevant Cargo metadata/check/test commands available in the environment. Report the new or changed boundary, dependency direction, exact icon association, documentation updates, and checks actually performed.
