---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-doctor-a524e6
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact doctor_reports_other_change_findings_as_an_advisory_finding for TC-cli-audit-attribution-doctor: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-doctor]
case_digest: [4c9fd3bb99b1b656b51d7bd8e4c5c94bd424670a503b0d208702a6b98b0c0b75]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - doctor_reports_other_change_findings_as_an_advisory_finding
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:2ba012b723adb96aa16100e8b009f0f09363fad1ae6f4fb4e5138cdbb400cb26
criteria: [DRIVE-17, CLI-4]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:03:03Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact doctor_reports_other_change_findings_as_an_advisory_finding for TC-cli-audit-attribution-doctor: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:03:03Z. The raw log stays in the machine-local store.
