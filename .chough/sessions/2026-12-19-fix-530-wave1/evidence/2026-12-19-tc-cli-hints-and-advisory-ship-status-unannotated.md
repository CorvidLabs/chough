---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-ship-status-unannotated
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_hint_naming_only_the_unwrapped_ship_status_step_is_annotated_with_nothing for TC-cli-hints-and-advisory-ship-status-unannotated: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-ship-status-unannotated]
case_digest: [483502f9089d1137ef8ea5dd057562dbca364910cfaf7ea132689b99e17d20ba]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_hint_naming_only_the_unwrapped_ship_status_step_is_annotated_with_nothing
exit_code: 0
duration_seconds: 1
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:dd912ce4a06655a2b14570fd5dd35bd68e96b3dc9ac44625d43e39207cd927e1
criteria: [DRIVE-21]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:25Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test change -- --exact a_hint_naming_only_the_unwrapped_ship_status_step_is_annotated_with_nothing for TC-cli-hints-and-advisory-ship-status-unannotated: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:25Z. The raw log stays in the machine-local store.
