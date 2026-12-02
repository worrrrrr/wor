# WOR Web

SvelteKit 3 (Svelte 5, TypeScript, Bun) client for the WOR workbench. It is
presentation only: agents, conversations, messages, settings, persistence, and
provider calls all live in the Rust services behind `/api`.

## Development

Start the Rust API first (from the repository root):

```sh
cargo run -p wor-server
```

Then run the Web app:

```sh
bun install
bun run dev
```

Vite proxies `/api` to `http://127.0.0.1:8787`, so no CORS setup is needed.

## Build

```sh
bun run build
```

`adapter-static` writes the SPA to `build/` with `index.html` as the fallback.
`wor-server` serves that directory automatically when present, or from
`WOR_WEB_DIR`.

## Checks

```sh
bun run check   # svelte-check
bun run test    # Vitest
bun run lint    # Prettier
```

## Configuration

Provider selection is stored through the API at `/api/settings`. For a local
Ollama instance use kind `open_ai_compatible`, base URL
`http://127.0.0.1:11434/v1`, and model `lfm3:1.7b`. Remote provider keys are read
from `WOR_API_KEY` by the server and are never stored in the browser or SQLite.
