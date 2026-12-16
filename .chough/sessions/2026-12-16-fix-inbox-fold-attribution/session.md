---
kind: session
id: 2026-12-16-fix-inbox-fold-attribution
aliases: [fix-inbox-fold-attribution]
objective: Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
pr: ""
criteria: [DRIVE-3]
requirements: [REQ-history-009]
cases: []
design: []
files: []
observations:
  - 2026-12-16-tc-history-inbox-fold-preserves-from-attribution
  - 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation
  - 2026-12-16-inbox-fold-red-first-repro
  - 2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
  - 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141
bugs: [2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history]
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Inbox fold keeps from-attribution and skips unrecorded observations
summary:
  - "Fixed REQ-history-009 (bug 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history): chough inbox fold now stores from <from>: <text> for decision, completed, and question entries, and skips observation entries with no backing evidence record (leaving them unfolded, warning on stderr, and listing them in JSON skipped). Verified: tests/sessions.rs 54/54, checkpoint 5/5, output_safety 8/8, records 19/19, workflow_authority 8/8, clippy clean, both new cases passing."
---
# Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)

## Goal

Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0).](evidence/2026-12-16-tc-history-inbox-fold-preserves-from-attribution.md)
- [Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0).](evidence/2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation.md)
- [Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions inbox_fold_ exited 101; inbox_fold_preserves_from_attribution_in_session_and_story failed with left \["keep the cache"\] vs right \["from agent-2: keep the cache"\] and inbox_fold_skips_unrecorded_observation_until_recorded failed with empty stderr warning.](evidence/2026-12-16-inbox-fold-red-first-repro.md)
- [Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0).](evidence/2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2.md)
- [Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0).](evidence/2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141.md)

## Open threads

## Timeline

- 2026-12-16T14:58:12Z · start · intent → intent · Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3) ^t-9a6e6a
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T14:58:12Z · advance · intent → design · Intent covered by existing HI criterion DRIVE-3 and filed bug 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history. ^t-ee576b
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T14:58:12Z · skip · design → plan · CLI record-folding behavior only; no visual or UI changes. ^t-5abfaf
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:01:01Z · advance · plan → build · Scope approved agent-driven by gemini-4-neon; advancing plan -> build. ^t-19df4d
  - native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
  - gate: native:approved
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:06:35Z · advance · build → test · Build complete: src/sessions.rs, tests/sessions.rs, case definitions, and changelog fragment ready; clippy and suites green. ^t-d4bcdb
  - native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
  - gate: native:verifying
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:06:37Z · advance · test → accept · Test complete: TC-history-inbox-fold-preserves-from-attribution and TC-history-inbox-fold-skips-unrecorded-observation passed and recorded. ^t-21c668
  - native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
  - gate: native:verifying
  - revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:09:21Z · direct-native-write · accept → accept · inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids's lifecycle records changed outside Chough: state.json removed, approvals.json removed, verification.json removed, verification-attempts.json removed; state verifying → none ^t-566aed
  - native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
  - revision: 6cca7c4dea33311d80318a55bacd5506b35a7b25
  - direct_write:
    - change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
    - files:
      - state.json: removed
      - approvals.json: removed
      - verification.json: removed
      - verification-attempts.json: removed
    - before_state: verifying
    - after_state: none
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:09:21Z · advance · accept → done · Agent-driven implementation review pass by gemini-4-neon per Leif 2026-12-15 dogfood self-ship ruling; native change verified, reviewed, and archived. Verdict: pass. ^t-1e8072
  - native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
  - gate: native:archived
  - revision: 6cca7c4dea33311d80318a55bacd5506b35a7b25
  - by: unknown agent (hc t1x6)
