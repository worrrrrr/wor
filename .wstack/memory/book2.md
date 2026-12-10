# book2 - Engineering Playbook

## Commands

~~~bash
# install
# dev
# test
# build
# e2e
~~~

## Mandatory sequence

1. AGENTS.md pointer + .wstack/AGENTS.md + BOOKMAIN.md
2. spec gate (references/spec.md) -> .wstack/state/SPEC.md
3. plan gate (references/plan.md) -> .wstack/state/plan.json
4. implement with references/ui.md + references/tdd.md
5. browser QA (references/qa.md) on HTTP(S) -> .wstack/qa
6. delivery gate (references/delivery.md) -> .wstack/evidence

## Definition of done

- Real app boots; real journey passes.
- Every requirement has implementation + test + runtime evidence.
- Production mock scan has 0 errors.
- Screenshots inspected.
- check-ledger and verify-delivery exit 0.

## Gotchas

- Add project-specific traps here.
