---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-next-aa0e62
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact next_attributes_findings_of_other_open_changes for TC-cli-audit-attribution-next: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-next]
case_digest: [b59f4d880de06f4779ad0ff12d67e9e652f8a1514afcdc0b176fc88c9d279017]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - next_attributes_findings_of_other_open_changes
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:19dbc218146e3f326209452722d0d7323ee7cc3ae0fbb58b92715a8a0d16ffb9
criteria: [DRIVE-17, CLI-4]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:02:59Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact next_attributes_findings_of_other_open_changes for TC-cli-audit-attribution-next: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:02:59Z. The raw log stays in the machine-local store.
