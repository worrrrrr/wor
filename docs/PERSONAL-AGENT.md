# Personal AI Agentic — แผนพัฒนาแบบทีละส่วน

> เป้าหมาย: ผู้ช่วยส่วนตัวที่รันบนเครื่องนี้ จำผู้ใช้ได้ ใช้ tools จริง และไม่ฝังความรู้ส่วนตัวลง weights

## 1. ภาพสุดท้าย

```
┌──────────────────────────────────────┐
│ CLI / TUI / Desktop (ภายหลัง)         │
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
| `calc` | exact math + computer engineering | ✅ 8 tests |
| `astro` | sun sign + year animal (ไม่มี ephemeris) | ✅ 2 tests |
| `plugin` | registry + tool adapters | ✅ Phase 1 (calc/astro/facts/notes/shell) |
| `agent` | agent loop + CLI + TUI + history | ✅ Phase 2 |
| `sandbox` | รันคำสั่งอย่างปลอดภัย (timeout/jail) | ✅ Phase 3 |
| `client` | OpenAI-compatible provider + tool loop | ✅ Phase 4 |

## 3. หลักการที่ห้ามแตก

1. **ความรู้ส่วนตัวอยู่นอก weights** — facts.tsv / notes.jsonl เท่านั้น
2. **Tool-first** — ถ้ามี tool ที่ตอบได้ ให้ tool ตอบ ไม่เดา
3. **โมเดลเล็กที่สุดที่งานนั้นต้องการ** — intent ใช้ classifier, คณิตใช้ calc, ภาษาเปิดกว้างค่อยใช้ LLM
4. **ทุก tool คืนผลจริงหรือ error ชัดเจน** — ห้าม mock ใน production
5. **Local-first** — ทำงานได้โดยไม่ต้องมี API; API เป็นทางเลือก
6. **ไม่แกล้งทำ domain ที่ยังไม่มี算法** — astro natal chart ต้องรอ ephemeris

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

**DoD:** `cargo test -p wor-plugin` ผ่าน และ `registry.list()` แสดง 4 tools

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
- transcript JSONL ต่อ session
- tests: scripted dialogue 10 กรณี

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
- tool-call protocol: JSON `{tool,args}`
- agent เลือก brain: `rules | local | api`
- tests: request serialization, fallback เมื่อ API ล่ม

**DoD:** `personal --brain api` ใช้ API ได้ และ fallback เป็น rules เมื่อไม่มี key

### Phase 5 — Memory + RAG (1–2 วัน)
**เป้าหมาย:** จำและดึงข้อมูลที่เกี่ยวข้อง ไม่ยัดทั้งหมดเข้า context

- knowledge: `recall(user, query)` เลือก note/fact ที่เกี่ยวข้อง
- session summary + user profile
- conflict resolution (newest wins + history)
- eval: จดข้าม session, เปลี่ยนใจ, recall ถูกข้อ

**DoD:** 100-case memory eval ผ่าน ≥ 90%

### Phase 6 — Evaluation Harness (ต่อเนื่อง)
- golden dialogues 100–300 กรณี
- วัด: tool-call accuracy, answer accuracy, latency, refusal rate
- regression gate ก่อน merge

### Phase 7 — Interface (2–3 วัน)
- TUI (ratatui) หรือ Desktop (Tauri + SvelteKit)
- core ยัง headless; UI เป็นแค่ชั้นแสดงผล

## 5. ลำดับที่แนะนำ

```
Phase 0 ✅ → Phase 1 → Phase 2 → Phase 3 → Phase 4 → Phase 5 → Phase 6 → Phase 7
```

เหตุผล: Phase 1–2 ทำให้ "personal agent" ใช้งานได้ก่อน; sandbox/client/memory ต่อยอดได้โดยไม่รื้อ

## 6. Definition of Done (ภาพสุดท้าย)

- [ ] `personal` เริ่มและจำข้าม session ได้
- [ ] tools จริง ≥ 4 ตัว (calc, astro, facts, notes)
- [ ] unknown ไม่แต่งคำตอบ
- [ ] eval 100+ กรณีผ่านเกณฑ์
- [ ] ไม่มีความรู้ส่วนตัวใน weights
- [ ] shell ปิดโดย default และมี timeout
- [ ] ทำงานได้แบบ local-only

## 7. ความเสี่ยง

| ความเสี่ยง | แผน |
|---|---|
| sandbox บน Windows ไม่ใช่ container | จำกัด cwd/timeout + เตือนผู้ใช้ + allowlist |
| โมเดล 1.3M ไม่ใช่ brain | ใช้ rules/classifier; LLM เป็นชั้นภาษา |
| astro ยังไม่มี ephemeris | ไม่ทำ chart จนมี core จริง |
| context ยาวเกิน | recall เฉพาะ note/fact ที่เกี่ยวข้อง |

## 8. ขั้นถัดไป

เริ่ม **Phase 1** ทันที: สร้าง `wor-plugin` registry + 4 tools แล้วรัน `cargo test -p wor-plugin`


## สถานะล่าสุด (MVP ครบทุก phase)

| Phase | สถานะ | หลักฐาน |
|---|---|---|
| 1 Plugin | ✅ | 4 tests, 5 tools |
| 2 Agent | ✅ | CLI + history + transcript, 5 tests |
| 3 Sandbox | ✅ | timeout/jail tests 3 |
| 4 Client | ✅ | OpenAI client + native `tool_calls` + text fallback, tests |
| 5 Memory | ✅ MVP | note context injection, tests |
| 6 Eval | ✅ | 22/22 cases |
| 7 TUI | ✅ MVP | `personal_tui` builds and opens |

**ยังไม่ใช่ parity กับสินค้า commercial:** ต้องมี ephemeris จริง, OS-level
sandbox, multi-user, cloud sync, และ evaluation ระดับพันเคส — แต่โครงนี้ต่อยอดได้โดยไม่รื้อ


## อัปเดตล่าสุด — advanced capabilities

| Feature | สถานะ | หลักฐาน |
|---|---|---|
| exact/linear/numeric solver (`3^x = x^9`) | ✅ | calc 12 tests, `calcx solve` |
| run command | ✅ | sandbox 3 tests, `/shell` opt-in |
| run code (python/node/rust/shell) | ✅ | plugin code tests, `/code` opt-in |
| western chart | ✅ | 10 placements, whole-sign houses, aspects |
| vedic chart | ✅ | sidereal, nakshatra, pada |
| bazi four pillars | ✅ | 甲辰/庚午/庚戌/壬午 verified |
| native tool-call API | ✅ | `PersonalAgent::client_turn` ใช้ `complete_with_tools` + `ToolRegistry::specs`; `crates/agent/tests/native_tools.rs` 6 tests |
| text protocol `TOOL name args` | ✅ fallback | ใช้เมื่อ provider ไม่คืน `tool_calls` (local model / OpenAI-compatible ที่ไม่รับ `tools`); tests เดิม |
| human design | ❌ | ต้องมี gate wheel + ephemeris layer |

**Native tool call** = provider ส่ง `tools` schema (จาก `ToolRegistry::specs`) ไปกับ request แล้วได้ `tool_calls` เป็น JSON
กลับมา แต่ละ call รันผ่าน `ToolRegistry::call` แล้วผลถูกส่งกลับเป็น `ChatMessage::tool_result`; error กลายเป็น `ERROR: <reason>`
ข้อเสียคือผูกกับ provider; text protocol `TOOL <name> <args>` จึงยังเป็น fallback ไม่ได้ถูกลบ


## Coding harness (Phase A core)

`cargo run -p wor-agent --bin harness -- --help`

- provider: deepseek | openai | ollama | custom | anthropic
- model/base-url/api-key ตั้งได้ทั้งหมด
- tools: read_file, write_file, apply_patch, list_dir, search_text, run_command, git_status, git_diff
- permission: read-only | ask | allow
- native tool-calls (OpenAI-compatible) + text fallback
- end-to-end test: read → patch → run python test → pass

| Capability | สถานะ | หลักฐาน |
|---|---|---|
| coding TUI | ✅ | `harness_tui` chat + tool trace + diff + approval |
| session resume | ✅ | session JSONL + `--resume` |
| repo map / context compaction | ✅ | `crates/agent/src/repo_map.rs`, tests |
| LSP diagnostics | ✅ | `crates/plugin/src/lsp.rs`, rust-analyzer verified |
| MCP tools | ✅ | `crates/plugin/src/mcp.rs`, echo server test |
| desktop shell | ✅ | `apps/desktop` Tauri, verified window |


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
cargo run -p wor-agent --bin harness -- --root . --diagnostics src/main.rs
```

- JSON-RPC over stdio (Content-Length), initialize/initialized/didOpen, publishDiagnostics
- server requests answered (workspace/configuration, registerCapability, diagnostic/refresh)
- servers: rust-analyzer, pyright-langserver, typescript-language-server, gopls, clangd
- agent tool: `lsp_diagnostics <path>`
- verified real: rust-analyzer reports E0308 for `let value: i32 = "not a number";`


## Live provider + desktop (verified)

- Ollama `lfm3:1.7b` via OpenAI-compatible endpoint: real read → patch → run test → ok (session target/live-session2.jsonl).
- Tauri desktop GUI renders and runs real tasks: task form, streaming trace, permission modal, answer.
- WebView2 data folder falls back to `%USERPROFILE%\.wor-harness` when AppData ACLs block the runtime.
- Streaming SSE + retry with backoff verified by tests.

- Test suite: 107 passing (workspace).
- Tool arguments accept both string and structured forms (`path`, `command`, arrays) and schemas guide the model.


## TUI-first (current focus)

```powershell
cargo run -p wor-agent --bin harness_tui -- --snapshot
cargo run -p wor-agent --bin harness_tui -- --root . --provider ollama --model lfm3:1.7b --mode ask
cargo run -p wor-agent --bin harness_tui -- --root live-demo --provider ollama --model lfm3:1.7b `
  --mode ask --task "Fix calcmod.py so python test_calc.py passes" --auto-approve `
  --transcript .wstack/qa/tui-events.txt --session .wstack/qa/tui-session2.jsonl
```

- live streaming bubble, tool trace, diff pane, approval modal (y/n), session resume
- shared TUI state in `crates/agent/src/tui.rs`; render test with ratatui TestBackend
- one-shot `--task` mode streams, auto-approves, writes a transcript, and prints the final frame
- desktop: verified window + approval modal + answer (`.wstack/qa/desktop-simple/`); NSIS bundle configured
