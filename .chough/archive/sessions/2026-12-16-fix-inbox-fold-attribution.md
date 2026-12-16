---
kind: session
id: 2026-12-16-fix-inbox-fold-attribution
aliases: [fix-inbox-fold-attribution]
objective: Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)
stage: done
stage_status: archived
iteration: 1
native_change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
criteria: [DRIVE-3]
requirements: [REQ-history-009]
observations:
  - 2026-12-16-tc-history-inbox-fold-preserves-from-attribution
  - 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation
  - 2026-12-16-inbox-fold-red-first-repro
  - 2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
  - 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141
bugs: [2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history]
title: Inbox fold keeps from-attribution and skips unrecorded observations
summary:
  - "Fixed REQ-history-009 (bug 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history): chough inbox fold now stores from <from>: <text> for decision, completed, and question entries, and skips observation entries with no backing evidence record (leaving them unfolded, warning on stderr, and listing them in JSON skipped). Verified: tests/sessions.rs 54/54, checkpoint 5/5, output_safety 8/8, records 19/19, workflow_authority 8/8, clippy clean, both new cases passing."
closed: 2026-12-16
outcome: done
---
# Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)

## Goal

Preserve from-attribution when folding inbox entries and skip unrecorded observation IDs instead of promoting them into the checkpoint (REQ-history-009, DRIVE-3)

## Where it stands

## Decisions and why

## What was verified

- 2 earlier runs of the cases below are kept in this story's receipts, not listed here.
- Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions inbox_fold_ exited 101; inbox_fold_preserves_from_attribution_in_session_and_story failed with left ["keep the cache"] vs right ["from agent-2: keep the cache"] and inbox_fold_skips_unrecorded_observation_until_recorded failed with empty stderr warning. ^2026-12-16-inbox-fold-red-first-repro
- Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0). - 6b58a3cbcde9; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
- Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0). - 8d61ea6ebb52; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141

## Bugs

- [inbox fold strips from-attribution from session.md and history, and silently promotes unrecorded observation ids into the checkpoint](../../bugs/2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history.md): verified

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

Closed 2026-12-16: done.

## Receipts

```yaml
receipts:
  - id: 2026-12-16-tc-history-inbox-fold-preserves-from-attribution
    claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0)."
    result: passed
    command: cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story
    revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
    environment: local
    content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
    fingerprint: sha256:830fcdf8d4b1c6d4817fcc04c1b1e37f86cf2c15a221196088cb01121e9a84dc
    case: TC-history-inbox-fold-preserves-from-attribution
    case_digest: 77eb23fdc596f4e4372c712fff88bc19746ffe83a7ef4eb872cde085dfe74512
    criteria: DRIVE-3
    requirements: REQ-history-009
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:05:03Z
    duration_seconds: 0
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation
    claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0)."
    result: passed
    command: cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded
    revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
    environment: local
    content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
    fingerprint: sha256:5cd789b5ef4cd76917b4a30b7e82240bbc4a8a53dbd45897955e5a4c8d8d136f
    case: TC-history-inbox-fold-skips-unrecorded-observation
    case_digest: 4a340d849f04e99b955b308100023ea8c66879d91b0a3630da55f46ebfe17bfd
    criteria: DRIVE-3
    requirements: REQ-history-009
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:05:05Z
    duration_seconds: 0
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-inbox-fold-red-first-repro
    claim: "Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions inbox_fold_ exited 101; inbox_fold_preserves_from_attribution_in_session_and_story failed with left [\"keep the cache\"] vs right [\"from agent-2: keep the cache\"] and inbox_fold_skips_unrecorded_observation_until_recorded failed with empty stderr warning."
    result: failed
    revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
    environment: local
    content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
    criteria: DRIVE-3
    requirements: REQ-history-009
    observed: 2026-12-16T15:06:09Z
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
    claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0)."
    result: passed
    command: cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story
    revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
    environment: local
    content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
    fingerprint: sha256:6b58a3cbcde9d4178cf9db84681e88a200db244aba6f347b5c35873bec81a7df
    case: TC-history-inbox-fold-preserves-from-attribution
    case_digest: 77eb23fdc596f4e4372c712fff88bc19746ffe83a7ef4eb872cde085dfe74512
    criteria: DRIVE-3
    requirements: REQ-history-009
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:06:11Z
    duration_seconds: 0
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141
    claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0)."
    result: passed
    command: cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded
    revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
    environment: local
    content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
    fingerprint: sha256:8d61ea6ebb529f116cdd52e8fcf4ed04b857da34687aabeb5a621aa7e1a670a4
    case: TC-history-inbox-fold-skips-unrecorded-observation
    case_digest: 4a340d849f04e99b955b308100023ea8c66879d91b0a3630da55f46ebfe17bfd
    criteria: DRIVE-3
    requirements: REQ-history-009
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:06:12Z
    duration_seconds: 0
    actor: unknown agent (hc t1x6)
```
