# WStack Workspace Contract

<!-- WSTACK:MANAGED:BEGIN -->
## Mandatory delivery workflow

This workspace uses the WStack skill suite. For every engineering request:

0. Read .wstack/memory/BOOKMAIN.md if it exists. Load only the book needed. Update it at session end.
1. Load the wstack skill and follow its playbook.
2. Run the spec gate (references/spec.md), then the plan gate (references/plan.md). Do not edit source before .wstack/state/SPEC.md and .wstack/state/plan.json pass.
3. Use references/ui.md for UI work and references/tdd.md for runtime wiring.
4. Verify with references/qa.md against the real HTTP(S) app, then references/delivery.md.
5. Do not claim completion until check-ledger.mjs and verify-delivery.mjs exit 0.

## Non-negotiables

- No mock, stub, fake data, or placeholder success in production source.
- No feature reduction and no deleting files/tests to hide a bug.
- Every explicit user requirement is traced to implementation + test + runtime evidence.
- The real app must boot and the real user journey must pass; file:// fixtures are not delivery evidence.
- Open and visually inspect every screenshot before claiming UI verification.

## Project commands

| Task | Command |
|---|---|
| Install | npm install |
| Dev | not detected - fill this in |
| Test | not detected - fill this in |
| Build | not detected - fill this in |
| E2E | fill in the real browser journey command |

## Known issues and fixes

When a non-obvious bug or regression is found, append one row. Do not delete old rows.

| Date | Symptom | Root cause | Fix | Test |
|---|---|---|---|---|
| 2026-12-10 | prepare_data failed with 'no TLS backend is configured' | ureq native-tls feature is not auto-selected; it must be passed to AgentBuilder | Pass Arc<native_tls::TlsConnector> to AgentBuilder::tls_connector | prepare_data fetched 1000 articles / 7.38M chars |
| 2026-12-10 | build_sft wrote 150k chars instead of 5.5M | break condition ge==gi was true after assigning gi=ge | Removed the break; rely on the while condition | build_sft prints total_chars=5500000 |
| 2026-12-10 | checkpoint load failed with shape mismatch [128,32] vs [32,128] | optimizer state keyed by all_vars index; VarMap order is unstable | Key optimizer moments by VarMap variable name via new_from_varmap | checkpoint_roundtrip_restores_logits_and_step |
| 2026-12-10 | TinyGpt forward failed with matmul rank mismatch | candle matmul requires equal rank; (B,T,D) x (D,V) is rank 3 vs 2 | Reshape to (B*T,D) before the tied head and back to (B,T,V) | forward_returns_batch_sequence_vocab_logits |
| 2026-12-10 | resume log showed 13M tok/s | tokens_seen included the previous run | Track run_tokens separately for the throughput display | resume log shows sane tok/s |
<!-- WSTACK:MANAGED:END -->
