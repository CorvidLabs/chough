---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-first-plan-to-build
aliases: []
claim: "Ran cargo test --locked --test stages -- --exact plan_to_build_advance_prints_the_worker_report_command_shape for TC-cli-hints-and-advisory-first-plan-to-build: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-first-plan-to-build]
case_digest: [ac41da1088f453fdec91dc8589b9d5882fddbd1f75b3bfeae13c430150b6f596]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - stages
  - "--"
  - "--exact"
  - plan_to_build_advance_prints_the_worker_report_command_shape
exit_code: 0
duration_seconds: 2
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:1ff6ac2e718a05cc608eb5ef9975d36e6d0198ee499b8cbb857582fa65dcf553
criteria: [DISC-1]
requirements: [REQ-cli-078]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:38Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test stages -- --exact plan_to_build_advance_prints_the_worker_report_command_shape for TC-cli-hints-and-advisory-first-plan-to-build: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:38Z. The raw log stays in the machine-local store.
