---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-no-other-change-d8ffa1
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_when_no_other_change_is_open for TC-cli-audit-attribution-no-other-change: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-no-other-change]
case_digest: [67d5eeb492efa4bb1a85e9758067f373295f2d26ed152b1d7707218cfc6b0512]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - change_audit_adds_no_attribution_when_no_other_change_is_open
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:629a8c992a9722f395cdad736c0a2612eac9c24688d78896f870f0e891b1779f
criteria: [DRIVE-20, DRIVE-17]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:02:57Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_when_no_other_change_is_open for TC-cli-audit-attribution-no-other-change: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:02:57Z. The raw log stays in the machine-local store.
