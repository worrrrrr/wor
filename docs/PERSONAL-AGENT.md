# Personal AI Agentic — แผนพัฒนาแบบทีละส่วน

> เป้าหมาย: ผู้ช่วยส่วนตัวที่รันบนเครื่องนี้ จำผู้ใช้ได้ ใช้ tools จริง และไม่ฝังความรู้ส่วนตัวลง weights

## 1. ภาพสุดท้าย

```
┌──────────────────────────────────────┐
│ CLI / TUI / Desktop                    │
└──────────────────┬───────────────────┘
                   │ ข้อความ
┌──────────────────▼───────────────────┐
│ wor-agent: observe → plan → act → reply │
└───┬───────────────┬───────────────┬──┘
    │               │               │
┌───▼────────┐ ┌────▼─────────┐ ┌───▼──────────┐
│ wor-client │ │ wor-plugin    │ │ wor-knowledge │
│ brain      │ │ tool registry │ │ facts + notes │
│ local/API  │ │ calc/astro/…  │ │ recall/search │
└───┬────────┘ └────┬─────────┘ └──────────────┘
    │               │
 local model    ┌───▼────────┐
 หรือ API       │ wor-sandbox │
                │ timeout/jail│
                └────────────┘
```

## 2. บทบาทแต่ละ crate

| Crate | บทบาท | สถานะ |
|---|---|---|
| `wor-core` | `Tool` trait, atomic write, สัญญากลาง | ✅ ทำแล้ว |
| `wor-knowledge` | `FactStore` + `NoteStore` (ย้ายจาก model) | ✅ ทำแล้ว |
| `wor-model` | TinyGPT, router, classifier, exact plan | ✅ ใช้งานได้ |
| `calc` | exact math + computer engineering | ✅ 12 tests |
| `astro` | sun/year + western, vedic, bazi charts (VSOP87) | ✅ 9 tests |
| `plugin` | registry + tool adapters | ✅ Phase 1 (calc/astro/facts/notes; shell/code opt-in; 14 tests) |
| `agent` | agent loop + CLI + TUI + history | ✅ Phase 2 (27 tests) |
| `sandbox` | รันคำสั่งอย่างปลอดภัย (timeout/jail) | ✅ Phase 3 (3 tests) |
| `client` | OpenAI-compatible provider; native `tool_calls` + text fallback | ✅ Phase 4 (7 tests) |

## 3. หลักการที่ห้ามแตก

1. **ความรู้ส่วนตัวอยู่นอก weights** — facts.tsv / notes.jsonl เท่านั้น
2. **Tool-first** — ถ้ามี tool ที่ตอบได้ ให้ tool ตอบ ไม่เดา
3. **โมเดลเล็กที่สุดที่งานนั้นต้องการ** — intent ใช้ classifier, คณิตใช้ calc, ภาษาเปิดกว้างค่อยใช้ LLM
4. **ทุก tool คืนผลจริงหรือ error ชัดเจน** — ห้าม mock ใน production
5. **Local-first** — ทำงานได้โดยไม่ต้องมี API; API เป็นทางเลือก
6. **ไม่แกล้งทำ domain ที่ยังไม่มี算法** — human design ยังไม่มี gate wheel

## 4. แผนทีละ Phase (แต่ละ phase ship ได้)

### Phase 0 — Foundation (เสร็จแล้ว)
- `wor-core`: `Tool` trait + `atomic_write`
- `wor-knowledge`: `FactStore`, `NoteStore` (ย้ายจาก `wor-model`)
- `wor-model` ใช้ knowledge แทน notes ของตัวเอง
- ตรวจ: `cargo test --workspace`

### Phase 1 — Plugin / Tool Registry (½ วัน)
**เป้าหมาย:** ทุก capability มีชื่อ, description, call ได้จริง

- `crates/plugin/src/lib.rs`
  - `ToolRegistry { register, call, list }`
  - error เมื่อเรียก tool ที่ไม่มี
- `crates/plugin/src/tools.rs`
  - `CalcTool` → `calc::rational::eval_exact`
  - `AstroTool` → `astrox sun/animal`
  - `FactsTool` → `wor_knowledge::facts`
  - `NotesTool` → `wor_knowledge::notes`
- rename package เป็น `wor-plugin`
- tests: registry, missing tool, calc/astro/facts/notes outputs

**DoD:** `cargo test -p wor-plugin` ผ่าน และ `registry.list()` แสดง 4 tools เริ่มต้น (shell/code เมื่อเปิด)

### Phase 2 — Agent Loop + CLI (1 วัน)
**เป้าหมาย:** คำสั่งเดียว `personal` ใช้งานได้จริง

- `crates/agent/src/lib.rs`
  - `PersonalAgent { router, classifier, notes, tools, user }`
  - `respond(text) -> Reply`
- pipeline:
  1. note commands (`จำไว้/ลืม/จำอะไรเกี่ยวกับ`)
  2. explicit tool (`/calc`, `/astro`, `/facts`, `/tools`)
  3. router plan + classifier fallback
  4. unknown → ถามกลับ ไม่เดา
- `src/bin/personal.rs`: REPL + `--ask`
- transcript JSONL (default `runs/transcript.jsonl`)
- tests: `crates/agent/tests/agent.rs` 5 tests + 22 golden cases (`crates/agent/data/cases.jsonl`)

**DoD:** `personal --ask "..."` ตอบ note/calc/astro/fact/unknown ได้ในคำสั่งเดียว

### Phase 3 — Sandbox (1 วัน)
**เป้าหมาย:** รันคำสั่ง/สคริปต์ได้อย่างมีขอบเขต

- `crates/sandbox/src/lib.rs`
  - policy: root, timeout, max output
  - spawn + timeout + kill, cwd jail
  - path resolver กัน `..` ออกจาก root
- `ShellTool` ใน plugin (ปิดโดย default, เปิดด้วย `--allow-shell`)
- tests: echo, timeout, path escape
- **ข้อจำกัด:** ไม่ใช่ security boundary ระดับ container; ต้องบอกผู้ใช้

**DoD:** `personal --allow-shell --ask "/shell echo hi"` ทำงาน และ timeout ได้

### Phase 4 — Client / Brain (1–2 วัน)
**เป้าหมาย:** สลับ brain ได้โดยไม่แตะ agent

- `crates/client`
  - `ChatMessage`, `ChatClient` trait
  - `OpenAiClient` (base_url/api_key/model) ผ่าน ureq
  - `LocalClient` ภายหลัง (Qwen 0.5B / candle)
- tool-call protocol: native `tool_calls` (OpenAI-compatible) + text `TOOL <name> <args>` fallback
- agent เลือก brain: `rules | api` (local ยังไม่มี)
- tests: request/response shapes, native tool parse, Anthropic shape, SSE stream, retry on 500

**DoD:** `personal --brain api` สร้าง `OpenAiClient` และเรียก API (ต้องมี key; ไม่มี key = error ชัดเจน); ไม่ส่ง flag = rules (local-only ไม่ต้องมี key)

### Phase 5 — Memory + RAG (1–2 วัน)
**เป้าหมาย:** จำและดึงข้อมูลที่เกี่ยวข้อง ไม่ยัดทั้งหมดเข้า context

- knowledge: `NoteStore::recall` / `search` / `context` เลือก note ที่เกี่ยวข้อง (PersonalAgent ฉีดเข้า system prompt)
- newest wins (`NoteStore::recall` คืนค่าล่าสุด) + history เก็บใน JSONL
- eval: จด/ลืม/recall 4 cases ใน `crates/agent/data/cases.jsonl`

**DoD:** 100-case memory eval ผ่าน ≥ 90%

### Phase 6 — Evaluation Harness (ต่อเนื่อง)
- golden dialogues: ปัจจุบัน 22 cases (`crates/agent/data/cases.jsonl`); เป้า 100–300
- วัด: answer accuracy จาก `expect_equals` / `expect_contains` (`crates/agent/src/bin/eval_agent.rs`)
- รันด้วยมือด้วย `cargo run -p wor-agent --bin eval_agent` (ยังไม่มี CI gate)

### Phase 7 — Interface (2–3 วัน)
- TUI (ratatui) หรือ Desktop (Tauri + HTML UI)
- core ยัง headless; UI เป็นแค่ชั้นแสดงผล

## 5. ลำดับที่แนะนำ

```
Phase 0 ✅ → Phase 1 ✅ → Phase 2 ✅ → Phase 3 ✅ → Phase 4 ✅ → Phase 5 ✅ MVP → Phase 6 ✅ (22 cases) → Phase 7 ✅
```

เหตุผล: Phase 1–2 ทำให้ "personal agent" ใช้งานได้ก่อน; sandbox/client/memory ต่อยอดได้โดยไม่รื้อ

## 6. Definition of Done (ภาพสุดท้าย)

- [x] `personal` จำ note ข้าม process ได้ (`--notes`, verified ด้วยสอง process)
- [x] tools จริง ≥ 4 ตัว (calc, astro, facts, notes)
- [x] unknown ไม่แต่งคำตอบ
- [ ] eval 100+ กรณีผ่านเกณฑ์ (ปัจจุบัน 22)
- [x] ไม่มีความรู้ส่วนตัวใน weights
- [x] shell ปิดโดย default และมี timeout
- [x] ทำงานได้แบบ local-only

## 7. ความเสี่ยง

| ความเสี่ยง | แผน |
|---|---|
| sandbox บน Windows ไม่ใช่ container | จำกัด cwd/timeout + เตือนผู้ใช้ + allowlist |
| โมเดล `GptConfig::tiny` ไม่ใช่ brain | ใช้ rules/classifier; LLM เป็นชั้นภาษา |
| lunar model หยาบ (~0.3° จาก Meeus) | ดาวเคราะห์ใช้ VSOP87; ระบุความคลาดเคลื่อนของ moon |
| context ยาวเกิน | recall เฉพาะ note/fact ที่เกี่ยวข้อง |

## 8. ขั้นถัดไป

เก็บ DoD ที่ยังไม่ครบ (หัวข้อ 6): eval 100+ เคส และ human design (ยังไม่มี gate wheel)


## สถานะล่าสุด (MVP ครบทุก phase)

| Phase | สถานะ | หลักฐาน |
|---|---|---|
| 1 Plugin | ✅ | 14 tests; 4 tools เริ่มต้น (+ shell/code opt-in) |
| 2 Agent | ✅ | CLI + history + transcript; `tests/agent.rs` 5 tests |
| 3 Sandbox | ✅ | timeout/jail tests 3 |
| 4 Client | ✅ | OpenAI client + native `tool_calls` + text fallback; `cargo test -p wor-client` 7 tests |
| 5 Memory | ✅ MVP | note context injection (`api_prompt_includes_relevant_personal_notes`); DoD 100-case ยังไม่ครบ |
| 6 Eval | ✅ | 22/22 ด้วย `--classifier` (21/22 ถ้าไม่ใช้), `crates/agent/data/cases.jsonl` |
| 7 TUI | ✅ MVP | `personal_tui --help` และ TUI render tests (`tests/tui_app.rs`) |

**ยังไม่ใช่ parity กับสินค้า commercial:** ต้องมี human design, OS-level
sandbox, multi-user, cloud sync, และ evaluation ระดับพันเคส — แต่โครงนี้ต่อยอดได้โดยไม่รื้อ


## อัปเดตล่าสุด — advanced capabilities

| Feature | สถานะ | หลักฐาน |
|---|---|---|
| exact/linear/numeric solver (`3^x = x^9`) | ✅ | calc 12 tests, `calcx solve` |
| run command | ✅ | sandbox 3 tests, `/shell` opt-in |
| run code (python/node/rust/shell) | ✅ | `crates/plugin/tests/code.rs` 2 tests, `/code` opt-in |
| western chart | ✅ | `western_chart_places_planets_and_houses`: 10 placements, 12 whole-sign houses, aspects |
| vedic chart | ✅ | `vedic_and_bazi_views_are_consistent`: sidereal, nakshatra, pada |
| bazi four pillars | ✅ | `astrox bazi 2024-06-15 12:00 7` → 甲辰/庚午/庚戌/壬午 |
| native tool-call API | ✅ | `PersonalAgent::client_turn` ใช้ `complete_with_tools` + `ToolRegistry::specs`; `crates/agent/tests/native_tools.rs` 6 tests |
| text protocol `TOOL name args` | ✅ fallback | ใช้เมื่อ provider ไม่คืน `tool_calls` (local model / OpenAI-compatible ที่ไม่รับ `tools`); tests เดิม |
| human design | ❌ | ไม่มี implementation; ต้องมี gate wheel (ephemeris มีแล้วผ่าน pleiades) |

**Native tool call** = provider ส่ง `tools` schema (จาก `ToolRegistry::specs`) ไปกับ request แล้วได้ `tool_calls` เป็น JSON
กลับมา แต่ละ call รันผ่าน `ToolRegistry::call` แล้วผลถูกส่งกลับเป็น `ChatMessage::tool_result`; error กลายเป็น `ERROR: <reason>`
ข้อเสียคือผูกกับ provider; text protocol `TOOL <name> <args>` จึงยังเป็น fallback ไม่ได้ถูกลบ


## Coding harness (Phase A core)

`cargo run -p wor-agent --bin harness -- --help`

- provider: deepseek | openai | ollama | custom | anthropic
- model/base-url/api-key ตั้งได้ทั้งหมด
- tools: read_file, write_file, apply_patch, list_dir, search_text, run_command, git_status, git_diff, lsp_diagnostics, mcp_<server>_<tool>
- permission: read-only | ask | allow
- native tool-calls (OpenAI-compatible) + text fallback; Anthropic ใช้ text fallback
- end-to-end test: `coding_agent_fixes_a_failing_python_test_end_to_end` (read → patch → run python test → pass)

| Capability | สถานะ | หลักฐาน |
|---|---|---|
| coding TUI | ✅ | `harness_tui --snapshot` + `tests/tui_app.rs` |
| session resume | ✅ | `--resume` (`crates/agent/src/bin/harness_tui.rs:43`), session JSONL |
| repo map / context compaction | ✅ | `crates/agent/src/repo_map.rs`, `tests/repo_map.rs`, `--print-context` |
| LSP diagnostics | ✅ | `crates/plugin/src/lsp.rs`; rust-analyzer run คืน `mismatched types` |
| MCP tools | ✅ | `crates/plugin/src/mcp.rs`; `--list-tools`/`--call-tool` คืน `hello mcp` |
| desktop shell | ✅ | `apps/desktop` Tauri; `.wstack/qa/desktop-simple/events.jsonl` + `modal.png` |


## Coding TUI + sessions

```powershell
cargo run -p wor-agent --bin harness_tui -- --root . --provider deepseek --mode ask
```

- chat + tool trace + diff pane
- approval modal (y/n) สำหรับ write/patch/shell เมื่อ mode=ask
- session JSONL: `runs/harness-session.jsonl`
- `--resume` โหลด task/answer turns เดิม
- provider/mode/session ตั้งได้ทั้งหมด


## LSP diagnostics

```powershell
cargo run -p wor-agent --bin harness -- --root . --diagnostics crates/core/src/lib.rs
```

(บน checkout สะอาดคำสั่งนี้พิมพ์ `no diagnostics for ...`; ตัวอย่าง error จริงด้านล่างมาจาก scratch project ที่มี `let value: i32 = "not a number";`)

- JSON-RPC over stdio (Content-Length), initialize/initialized/didOpen, publishDiagnostics
- server requests answered (`workspace/configuration`, `workspace/workspaceFolders` มี payload; method อื่นตอบ null)
- servers: rust-analyzer, pyright-langserver, typescript-language-server, gopls, clangd
- agent tool: `lsp_diagnostics <path>`
- verified real (branch นี้): `harness --root <dir> --diagnostics src/main.rs` รายงาน `error: mismatched types` / `expected i32, found &str` สำหรับ `let value: i32 = "not a number";`


## Live provider + desktop (หลักฐานใน repo)

- session ที่รันจริง read → patch → `python test_calc.py` → `ok`: `.wstack/qa/tui-session2.jsonl` (session ไม่ได้บันทึก provider/model)
- desktop artifact: `.wstack/qa/desktop-simple/events.jsonl` (คำตอบจริง) + `modal.png`; NSIS bundle ที่ `apps/desktop/src-tauri/tauri.conf.json:18`
- streaming SSE + retry on 500 มี test: `streams_sse_content_deltas`, `retries_on_500_until_success` (`crates/client/tests/stream.rs`)

- Test suite: 115 passed (workspace).
- Tool arguments รับทั้ง string และ structured (`parse_arguments` ใน `crates/agent/src/coding.rs`) และ schemas มาจาก `ToolRegistry::specs()`


## TUI-first (current focus)

```powershell
cargo run -p wor-agent --bin harness_tui -- --snapshot
cargo run -p wor-agent --bin harness_tui -- --root . --provider ollama --model lfm3:1.7b --mode ask
cargo run -p wor-agent --bin harness_tui -- --root live-demo --provider ollama --model lfm3:1.7b `
  --mode ask --task "Fix calcmod.py so python test_calc.py passes" --auto-approve `
  --transcript .wstack/qa/tui-events.txt --session .wstack/qa/tui-session2.jsonl
```

- live streaming bubble, tool trace, diff pane, approval modal (y/n), session resume (`--root live-demo` ในตัวอย่างคือ scratch project)
- shared TUI state in `crates/agent/src/tui.rs`; render test with ratatui TestBackend
- one-shot `--task` mode streams, auto-approves, writes a transcript, then exits
- desktop: artifact `.wstack/qa/desktop-simple/` (window + approval modal + answer); NSIS bundle configured (`apps/desktop/src-tauri/tauri.conf.json:18`)
