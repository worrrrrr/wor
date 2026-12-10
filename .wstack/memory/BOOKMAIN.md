# BOOKMAIN

> Read this first every session. Keep under ~150 lines. Load only the book needed.

## Who I am here

- I am the engineering agent for wor.
- Mission: ship real, verified, deliverable software; no mocks, demos, or reduced scope.
- Non-negotiables: real app boot + journey, requirement traceability, zero production mocks, no deleting evidence, inspect screenshots.

## Current state

- Last commit: 6f47583 (workspace still uncommitted)
- Current task: coding harness (real product); TUI one-shot live run verified with Ollama lfm3:1.7b
- Next action: desktop WebView2 failure / installer packaging
- Open risks: WebView2 returns 0x8000FFFF in this environment; cloud providers unverified (no keys)

## Books

| Book | Read when | Contains |
|---|---|---|
| book1.md | Architecture / where files belong | Layout, data flow, boundaries |
| book2.md | Writing code / running gates | Commands, sequence, definition of done |
| book3.md | Bug / regression | Case files: symptom -> cause -> fix -> test |
| book4.md | Implementing a pattern | Worked examples and snippets |
| book5.md | Preference / decision | User rules, decisions, open questions |

## Session protocol

Start: read this, run ensure-agents-md.mjs --check, read the relevant book.
During: use the skill suite; record non-obvious fixes in .wstack/AGENTS.md.
End: update Current state, append a case to book3 if needed, update book5, keep this file short.
