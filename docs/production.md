# Production operations

This document describes the deployed security and reliability behavior of the
WOR server. It is a baseline, not a claim of full enterprise readiness; see the
remaining gaps at the end.

## Security model

- The server binds `127.0.0.1:8787` by default.
- Binding a non-loopback address **requires** `WOR_API_TOKEN`; startup fails
  otherwise. With a token set, every `/api/*` route except `/api/health`
  requires `Authorization: Bearer <token>` (constant-time comparison, 401 with
  `WWW-Authenticate: Bearer` on failure).
- Tokens must be at least 16 characters and are read only from the environment.
  Provider API keys (`WOR_API_KEY`) follow the same rule. Neither is stored in
  SQLite, returned by the API, or printed at startup.
- Responses carry `X-Content-Type-Options: nosniff`, `X-Frame-Options: DENY`,
  `Referrer-Policy: no-referrer`, and a baseline CSP.
- JSON request bodies are limited to 2 MiB.
- Tool execution is deny-by-default: the registry supplies metadata, the policy
  must allow the tool, and only then does the executor run.
- SQLite uses WAL, foreign keys, a 5-second busy timeout, and versioned
  migrations in `schema_migrations`.

## Running

```sh
# Local, no token
cargo run -p wor-server

# Shared host: token is mandatory
WOR_ADDR=0.0.0.0:8787 WOR_API_TOKEN="$(openssl rand -hex 24)" cargo run -p wor-server
```

Put a TLS-terminating reverse proxy (nginx, Caddy, or a cloud load balancer) in
front of the server when it leaves loopback. The server speaks plain HTTP.

## Data and recovery

- Database path: `WOR_DB_PATH` (default `wor.sqlite3`).
- Migrations apply automatically and transactionally on open.
- Back up with SQLite's online backup while the server is running, for example
  `sqlite3 wor.sqlite3 ".backup 'wor-backup.sqlite3'"`, or stop the server and
  copy the database file (plus `-wal` and `-shm` if present). Prefer the online
  backup command when the server is live.
- Readiness (`/api/ready`) performs a database read; use it for load balancers.
  `/api/health` is a liveness check.

## Quality gates

CI runs on every push and pull request:

- `cargo fmt --all -- --check`
- `cargo clippy --workspace --all-targets -- -D warnings`
- `cargo test --workspace --all-targets`
- Web: `bun run lint`, `bun run check`, `bun run test`, `bun run build`

## Remaining production gaps

These are tracked, not hidden:

- Structured tracing, request IDs, metrics, and audit logs.
- Rate limiting and per-client quotas.
- Automated backup/restore tooling and retention policy.
- Desktop/TUI accessibility, Thai glyph support in legacy consoles, and
  automated UI interaction tests.
- Web accessibility audit, CSP nonces/hashes instead of inline allowances.
- Packaging/installers, code signing, SBOM, and dependency/license policy.
