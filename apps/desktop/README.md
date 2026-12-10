# wor-harness desktop

Tauri 2 shell around `wor-agent`. The window is a real desktop client for the coding agent:
task form (root, provider, model, permission mode), streaming agent text, tool-call trace,
permission modal for writes/shell, and the final answer.

```powershell
# API key comes from the environment, e.g. DEEPSEEK_API_KEY
cargo run -p wor-desktop

# local Ollama
$env:WOR_DESKTOP_PROVIDER = "ollama"
$env:WOR_DESKTOP_MODEL = "lfm3:1.7b"
cargo run -p wor-desktop
```

## Automated / CI run

The UI can bootstrap itself from the environment, submit the task, and exit when the agent is done:

```powershell
$env:WOR_DESKTOP_ROOT = "C:\path\to\workspace"
$env:WOR_DESKTOP_PROVIDER = "ollama"
$env:WOR_DESKTOP_MODEL = "lfm3:1.7b"
$env:WOR_DESKTOP_MODE = "ask"
$env:WOR_DESKTOP_TASK = "Fix the failing test"
$env:WOR_DESKTOP_AUTORUN = "1"
$env:WOR_DESKTOP_EXIT_ON_DONE = "1"
$env:WOR_DESKTOP_EVENT_LOG = "desktop-events.jsonl"
cargo run -p wor-desktop
```

`WOR_DESKTOP_EVENT_LOG` receives one JSON object per line (`delta`, `tool`, `approval`, `answer`,
`error`, `done`), which is the same stream the webview renders. `WOR_DESKTOP_HEADLESS=1` runs the
agent without a window (useful on machines without a desktop session).

## WebView2 data directory

WebView2 needs a user data folder its browser process can write to. The app tries, in order:

1. `WOR_DESKTOP_WEBVIEW_DATA` (explicit override)
2. the per-user app data dir (`...\com.wor.harness\EBWebView`)
3. `<exe dir>\.wor-webview2`
4. `<cwd>\.wor-webview2`

If a locked-down Windows profile denies the AppData ACL to the WebView2 browser process
(`0x8000FFFF` / "Access is denied"), the portable fallbacks keep the app working. Set
`WOR_DESKTOP_WEBVIEW_DATA` to put the profile somewhere specific.

## Tests

```powershell
cargo test --workspace
```