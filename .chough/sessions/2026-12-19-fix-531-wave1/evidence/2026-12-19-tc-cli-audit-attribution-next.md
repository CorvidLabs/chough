---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-next
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact next_attributes_findings_of_other_open_changes for TC-cli-audit-attribution-next: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-next]
case_digest: [9112ff7e4d0454752814fc1d7726f4c720b6aef59ce52a0d82c169bdc545a809]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:ebf924a92b2c9c0cad21aaeeb33828ac4bb286b2a487782ebbb287c3328e304e
criteria: [DRIVE-17, CLI-4]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:33Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact next_attributes_findings_of_other_open_changes for TC-cli-audit-attribution-next: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:33Z. The raw log stays in the machine-local store.
