# sv

Everything you need to build a Svelte project, powered by [`sv`](https://github.com/sveltejs/cli).

## Creating a project

If you're seeing this, you've probably already done this step. Congrats!

```sh
# create a new project
npx sv create my-app
```

To recreate this project with the same configuration:

```sh
# recreate this project
bun x sv@1.9.0 create --template minimal --types ts --add prettier tailwindcss="plugins:none" sveltekit-adapter="adapter:static" --install bun ./
```

## Adding features

Add features to your project with `sv add`:

```sh
npx sv add
```

For example, to add Tailwind CSS:

```sh
npx sv add tailwindcss
```

## Developing

Once you've created a project and installed dependencies with `npm install` (or `pnpm install` or `yarn`), start a development server:

```sh
npm run dev

# or start the server and open the app in a new browser tab
npm run dev -- --open
```

## Building

To create a production version of your app:

```sh
npm run build
```

You can preview the production build with `npm run preview`.

## wor chat

Local-first chat UI for the personal agent. Conversations live in SQLite on the server (`bun:sqlite`), tokens stream from Ollama through `/api/chat`.

```sh
ollama serve                     # http://127.0.0.1:11434
ollama pull lfm3:1.7b            # any model that supports tools
bun run dev                      # http://localhost:5173
bun run build && bun run start   # http://localhost:3000
```

Production runs need `ORIGIN` to match the URL you open, because remote functions reject requests whose `Origin` does not match the app origin:

```sh
ORIGIN=http://localhost:3000 bun run start
```

`OLLAMA_BASE_URL` overrides the Ollama endpoint on the server; the sidebar field overrides it per request. Model, endpoint, temperature and instructions live in `localStorage`. Conversations are stored in `data/wor.db` (`WOR_DATA_DIR` changes the folder).

Architecture:

```
browser ──POST /api/chat─────► SvelteKit ──► streamText ──► Ollama
        ◄── UI message SSE ──┘

browser ──/_app/remote/...──► chat.remote.ts ──► bun:sqlite (data/wor.db)
browser ──GET /api/models───► SvelteKit ──► /api/tags ──► Ollama
```

Routes: `/` is the overview — a composer plus recent chats. Sending from it creates a conversation and navigates with `goto('/chat/[id]', { state: { prompt } })`; `/chat/[id]` loads its conversation through the `getChat` query, sends the carried prompt once, then clears it with a shallow `goto`. There is no `+page.server.ts`; all reads and writes go through remote functions.

| Path                                                   | Role                                                                                              |
| ------------------------------------------------------ | ------------------------------------------------------------------------------------------------- |
| `src/lib/remote/chat.remote.ts`                        | `conversations`, `getChat` queries; `ensureChat`, `createChat`, `saveChat`, `deleteChat` commands |
| `src/lib/server/conversations.ts`                      | SQLite store (`bun:sqlite`, WAL, messages as JSON rows)                                           |
| `src/routes/api/chat/+server.ts`                       | validates the request, runs `streamText`, returns `createUIMessageStreamResponse`                 |
| `src/routes/api/models/+server.ts`                     | proxies `/api/tags`                                                                               |
| `src/lib/server/ollama.ts`                             | server-only Ollama client and endpoint resolution                                                 |
| `src/lib/chat/protocol.ts`                             | zod schemas and shared types                                                                      |
| `src/lib/chat/config.svelte.ts`                        | settings singleton, persisted                                                                     |
| `src/lib/components/chat`, `src/lib/components/layout` | chat view, message list, composer, sidebars                                                       |

Chat streaming stays on `/api/chat` because a `command` returns one value and cannot stream tokens. Everything else uses remote functions.

Only current APIs are used: standalone `toUIMessageStream()`, `createUIMessageStreamResponse()`, `safeValidateUIMessages()`, the `instructions` option, and `query`/`command` from `$app/server`. Deprecated `result.toUIMessageStream()`, `result.toUIMessageStreamResponse()`, `onStepFinish`, `onFinish` and `system` are not used.
