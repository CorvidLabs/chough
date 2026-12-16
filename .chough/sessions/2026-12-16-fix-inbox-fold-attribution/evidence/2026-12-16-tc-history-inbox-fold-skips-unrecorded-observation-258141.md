---
kind: evidence
id: 2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-history-inbox-fold-skips-unrecorded-observation]
case_digest: [4a340d849f04e99b955b308100023ea8c66879d91b0a3630da55f46ebfe17bfd]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - inbox_fold_skips_unrecorded_observation_until_recorded
exit_code: 0
duration_seconds: 0
revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
environment: local
fingerprint: sha256:8d61ea6ebb529f116cdd52e8fcf4ed04b857da34687aabeb5a621aa7e1a670a4
criteria: [DRIVE-3]
requirements: [REQ-history-009]
contracts: [specs/history/history.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T15:06:12Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test sessions -- --exact inbox_fold_skips_unrecorded_observation_until_recorded for TC-history-inbox-fold-skips-unrecorded-observation: passed (exit 0).**

Recorded as passed in local at revision fd3f221d7c9e, observed 2026-12-16T15:06:12Z. The raw log stays in the machine-local store.
