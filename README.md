# WOR

A Rust workspace for composable engines and tools.

## Workspace

- `crates/*`: reusable Rust libraries and the CLI package.
- `apps/*`: user-facing applications.

The root `wor` package remains the workspace's entry-point binary. The existing `calc` and `astro` libraries are preserved as `wor-calc` and `wor-astro`.

See [crates/README.md](crates/README.md) for the crate layout and Material Icon Theme folder-name mappings.
