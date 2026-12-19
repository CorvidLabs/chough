---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-doctor-quiet
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact doctor_reports_no_audit_finding_when_no_other_change_is_open for TC-cli-audit-attribution-doctor-quiet: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-doctor-quiet]
case_digest: [766ecd0c976dfbda326bebc0c3838f457845edefbb42c247ed50d838f595920c]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:06f52bb5d8de13f6ad2a2dca002a50ba4a199b71a6bb129ef4704e7ca8d6b3e5
criteria: [DRIVE-17]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:39Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact doctor_reports_no_audit_finding_when_no_other_change_is_open for TC-cli-audit-attribution-doctor-quiet: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:39Z. The raw log stays in the machine-local store.
