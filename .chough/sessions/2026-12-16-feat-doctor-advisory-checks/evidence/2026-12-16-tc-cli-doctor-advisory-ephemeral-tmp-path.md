---
kind: evidence
id: 2026-12-16-tc-cli-doctor-advisory-ephemeral-tmp-path
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero for TC-cli-doctor-advisory-ephemeral-tmp-path: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-advisory-ephemeral-tmp-path]
case_digest: [56ed1a8b62b79ca1e222349de62b49edeb470f316669ee1612dd45957cd31d3b]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero
exit_code: 0
duration_seconds: 1
revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
content: 0af16b384aa57e72965d0742863c3d9e567f3b2933707dd9b35dc5d1b5563362
environment: local
fingerprint: sha256:45278eac627b73a247a2acb429bab625554c4613330edc2b6389eb44fde7adf1
criteria: [DRIVE-24]
requirements: [REQ-cli-079]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T15:47:35Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test doctor -- --exact doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero for TC-cli-doctor-advisory-ephemeral-tmp-path: passed (exit 0).**

Recorded as passed in local at revision cd7447192989, observed 2026-12-16T15:47:35Z. The raw log stays in the machine-local store.
