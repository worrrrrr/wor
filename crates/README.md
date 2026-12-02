# Crates

Every crate directory in this workspace must have a matching built-in folder association in Material Icon Theme's `specific` folder theme. A crate without a semantically appropriate association is not kept as a standalone crate; its responsibility must live inside a suitable existing crate or wait until a suitable icon-backed module is justified.

## Folder and icon pairs

| Directory | Material Icon Theme association | Responsibility |
| --- | --- | --- |
| `agent` | `folder-robot` | AI agents and orchestration |
| `astro` | `folder-astro` | Astronomy and astrodynamics |
| `auto` | `folder-generator` | Automation and workflows |
| `calc` | `folder-functions` | Mathematics and calculation |
| `cli` | `folder-command` | Command-line application |
| `command` | `folder-command` | Command definitions and execution |
| `context` | `folder-context` | Execution and agent context |
| `core` | `folder-core` | Shared foundations and cross-cutting primitives |
| `desktop` | `folder-desktop` | Desktop application |
| `models` | `folder-class` | Shared data models and schemas |
| `scripts` | `folder-scripts` | Script execution and scripting support |
| `security` | `folder-secure` | Permission checks and security policies |

The workspace roots `crates` and `apps` also have built-in associations. Names are checked against the theme's `folderNames` mappings; the association must also fit the module's meaning. No custom icon associations or VS Code settings are required.

Crates without a suitable name-and-icon pair (`runtime`, `registry`, `file`, `network`, and `system`) were removed as standalone crates. Their placeholder implementations contained no functionality to migrate. Add those capabilities to an existing crate when they become concrete, rather than creating unmatched top-level modules.
