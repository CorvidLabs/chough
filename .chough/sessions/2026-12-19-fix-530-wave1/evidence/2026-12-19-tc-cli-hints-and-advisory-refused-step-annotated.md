---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-refused-step-annotated
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_refused_check_annotates_the_rerun_hint_on_stderr for TC-cli-hints-and-advisory-refused-step-annotated: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-refused-step-annotated]
case_digest: [2e666972ef46bb833a0d1b3318b183091b246113c8e95fb2f655800552566f39]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_refused_check_annotates_the_rerun_hint_on_stderr
exit_code: 0
duration_seconds: 0
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:e673b3bea8263daf5eda5139bfb89e27b043fa3f172299aa41fc9504ca6409db
criteria: [DRIVE-21]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:24Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test change -- --exact a_refused_check_annotates_the_rerun_hint_on_stderr for TC-cli-hints-and-advisory-refused-step-annotated: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:24Z. The raw log stays in the machine-local store.
