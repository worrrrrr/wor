# Crates

Each directory is an independent Rust package in the WOR workspace. Package names use the `wor-*` prefix. Directory names follow Material Icon Theme's built-in folder associations when the association accurately describes the module; otherwise, the precise technical name is retained and the theme's default folder icon is used.

## Folder icon audit

| Directory | Theme association | Decision |
| --- | --- | --- |
| `calc` | Functions / math | Keep |
| `astro` | Astro | Keep |
| `command` | Command | Keep |
| `auto` | Generator | Keep |
| `core` | Core | Keep |
| `context` | Context | Keep |
| `agent` | Robot | Keep |
| `scripts` | Scripts | Keep |
| `cli` | Command | Keep |
| `models` | Class / models | Keep |
| `desktop` | Desktop | Keep |
| `security` | Secure / security | Renamed from `permission` |
| `runtime` | Default folder | Keep the precise runtime term |
| `registry` | Default folder | Keep the precise registry term |
| `file` | Default folder | Keep the precise file abstraction term |
| `network` | Default folder | Keep the precise networking term |
| `system` | Default folder | Keep the precise system term |

The root `crates` and `apps` directories also have built-in associations. No custom icon associations or VS Code settings are needed.
