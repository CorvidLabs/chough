---
kind: session
id: 2026-12-19-fix-528-wave1
aliases: [fix-528-wave1]
objective: "Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'"
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: fix-528
pr: ""
criteria: [FLOW-14]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers:
  - "SpecSync definition approval for fix-528 is needed before chough change check --commit: the change is draft and check refuses ('cannot check the change while fix-528 is draft'). chough change approve records an approval only for a configured human (0xLeif is the only one), and the dispatch forbids running specsync change approve directly and forbids recording Leif's second-hand quoted batch words as his approval (a dispatch is never an approval). Needed: an approval recorded in Leif's own words with a citation that resolves to his message, or explicit authorization for the agent to record the definition approval as itself under the repo's 2026-12-15 dogfood ruling."
waiting_on_human:
  - gate: "Approve the scope of fix-528-wave1 (chough #528)"
    holds: plan
    drives: approve
    opened: 2026-12-19T15:22:04Z
run_consents: []
next: "Once the definition approval is recorded: chough change check fix-528 --commit to materialize REQ-cli-083, then commit the materialization state and push fix/528-refused-check-restores-tree (no PR); stop before review/ship."
---
# Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'

## Goal

Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'

## Where it stands

- Fix implemented in src/change.rs (CheckSnapshot capture/restore + restore note in write() for the check step); 5 integration tests + 1 unit test in tests/change.rs and src/change.rs, red first then green; cargo test --locked, fledge run fmt, fledge run lint all exit 0; chough change new fix-528, answers, artifacts, delta adding REQ-cli-083, changelog fragment, chough change ready passes (exit 0).

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-19T15:22:04Z · start · intent → intent · Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all' ^t-2d6b05
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - by: unknown agent (hc t1x6)
- 2026-12-19T15:22:04Z · gate-opened · intent → intent · Approve the scope of fix-528-wave1 (chough #528) ^t-43930b
  - revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
