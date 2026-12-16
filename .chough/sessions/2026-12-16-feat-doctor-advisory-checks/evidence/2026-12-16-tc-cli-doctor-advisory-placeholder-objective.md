---
kind: evidence
id: 2026-12-16-tc-cli-doctor-advisory-placeholder-objective
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero for TC-cli-doctor-advisory-placeholder-objective: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-advisory-placeholder-objective]
case_digest: [6a6cc24acb081d0015456d4fac9921c9a598c32303d122e996cd65e87245fb65]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_reports_advisory_placeholder_objective_and_exits_zero
exit_code: 0
duration_seconds: 1
revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
content: 0af16b384aa57e72965d0742863c3d9e567f3b2933707dd9b35dc5d1b5563362
environment: local
fingerprint: sha256:746733527a4ed62852799856c5759810fdf2fb51c0f7ea92206c67eb35346d9b
criteria: [DRIVE-24]
requirements: [REQ-cli-079]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T15:47:33Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_placeholder_objective_and_exits_zero for TC-cli-doctor-advisory-placeholder-objective: passed (exit 0).**

Recorded as passed in local at revision cd7447192989, observed 2026-12-16T15:47:33Z. The raw log stays in the machine-local store.
