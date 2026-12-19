---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-doctor
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact doctor_reports_other_change_findings_as_an_advisory_finding for TC-cli-audit-attribution-doctor: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-doctor]
case_digest: [2d9f68103a32c06be7e8626efcedd02a51bd4fc3f305372540a19fb3fefae786]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:78debd28ded7aed2658deade8dba6256aa6999b447c1c47af8edb28f5c1b3bf9
criteria: [DRIVE-17, CLI-4]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:37Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact doctor_reports_other_change_findings_as_an_advisory_finding for TC-cli-audit-attribution-doctor: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:37Z. The raw log stays in the machine-local store.
