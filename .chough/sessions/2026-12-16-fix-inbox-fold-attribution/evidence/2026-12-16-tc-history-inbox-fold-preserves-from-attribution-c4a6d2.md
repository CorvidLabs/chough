---
kind: evidence
id: 2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-history-inbox-fold-preserves-from-attribution]
case_digest: [77eb23fdc596f4e4372c712fff88bc19746ffe83a7ef4eb872cde085dfe74512]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - inbox_fold_preserves_from_attribution_in_session_and_story
exit_code: 0
duration_seconds: 0
revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
environment: local
fingerprint: sha256:6b58a3cbcde9d4178cf9db84681e88a200db244aba6f347b5c35873bec81a7df
criteria: [DRIVE-3]
requirements: [REQ-history-009]
contracts: [specs/history/history.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T15:06:11Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test sessions -- --exact inbox_fold_preserves_from_attribution_in_session_and_story for TC-history-inbox-fold-preserves-from-attribution: passed (exit 0).**

Recorded as passed in local at revision fd3f221d7c9e, observed 2026-12-16T15:06:11Z. The raw log stays in the machine-local store.
