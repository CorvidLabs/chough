---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-doctor-quiet-d78876
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact doctor_reports_no_audit_finding_when_no_other_change_is_open for TC-cli-audit-attribution-doctor-quiet: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-doctor-quiet]
case_digest: [79dee436a475241779846201e365880038b522079fa0e2cd07b8818431d7e814]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - doctor_reports_no_audit_finding_when_no_other_change_is_open
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:e0d823957c759cb90f0074ed910af78be78a3507964522975703402631fb5352
criteria: [DRIVE-17]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:03:04Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact doctor_reports_no_audit_finding_when_no_other_change_is_open for TC-cli-audit-attribution-doctor-quiet: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:03:04Z. The raw log stays in the machine-local store.
