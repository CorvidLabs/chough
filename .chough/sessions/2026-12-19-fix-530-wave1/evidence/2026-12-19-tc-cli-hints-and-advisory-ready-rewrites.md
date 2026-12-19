---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-ready-rewrites
aliases: []
claim: "Ran cargo test --locked --test ready -- --exact ready_rewrites_check_new_and_ship_and_leaves_ship_status_alone for TC-cli-hints-and-advisory-ready-rewrites: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-ready-rewrites]
case_digest: [fa44b7cd5b454905d05673fb637100731377cd51b56c3f9630bcaeb25470454c]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - ready
  - "--"
  - "--exact"
  - ready_rewrites_check_new_and_ship_and_leaves_ship_status_alone
exit_code: 0
duration_seconds: 5
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:283dd11b382b523ffe269ea9dcbc28dcb81c4b3f909889034d1838e056c01362
criteria: [DRIVE-21]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:32Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test ready -- --exact ready_rewrites_check_new_and_ship_and_leaves_ship_status_alone for TC-cli-hints-and-advisory-ready-rewrites: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:32Z. The raw log stays in the machine-local store.
