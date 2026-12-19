---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-labels-other-findings-8aa46d
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_labels_each_finding_with_its_owning_change for TC-cli-audit-attribution-labels-other-findings: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-labels-other-findings]
case_digest: [2f496fb7ff283c8eb34638c1e480a44c0115e539bf3571d4414642639108fd86]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - change_audit_labels_each_finding_with_its_owning_change
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:2086a296a00603d2fd0dfdbc92c5c02888dd1de5a8aafbec8f8ed3e66c57ae36
criteria: [DRIVE-20, DRIVE-17, CLI-4]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:02:07Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_labels_each_finding_with_its_owning_change for TC-cli-audit-attribution-labels-other-findings: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:02:07Z. The raw log stays in the machine-local store.
