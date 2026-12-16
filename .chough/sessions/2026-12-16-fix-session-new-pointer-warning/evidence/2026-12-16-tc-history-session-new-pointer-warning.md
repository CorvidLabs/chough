---
kind: evidence
id: 2026-12-16-tc-history-session-new-pointer-warning
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer for TC-history-session-new-pointer-warning: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-history-session-new-pointer-warning]
case_digest: [17b3ee7d71d2e1a249e3ce2c4025169472a23ce101aa17372edeb7e719ac4133]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - session_new_warns_and_reports_previous_when_flipping_active_pointer
exit_code: 0
duration_seconds: 0
revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
content: ef3c237c78ad092b739873f8147c706988d3be6e4491b3f1baf66fc0a60da810
environment: local
fingerprint: sha256:a3c2d221e18643fa74b8e78a90be6224898d255cbd57ac3d394a4aaf84d103d5
criteria: [DRIVE-3]
requirements: [REQ-history-006]
contracts: [specs/history/history.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T15:38:33Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer for TC-history-session-new-pointer-warning: passed (exit 0).**

Recorded as passed in local at revision cd7447192989, observed 2026-12-16T15:38:33Z. The raw log stays in the machine-local store.
