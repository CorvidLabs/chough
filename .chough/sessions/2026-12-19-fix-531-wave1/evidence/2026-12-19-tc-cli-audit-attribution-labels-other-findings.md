---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-labels-other-findings
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_labels_each_finding_with_its_owning_change for TC-cli-audit-attribution-labels-other-findings: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-labels-other-findings]
case_digest: [8e9be98867e43b7c001ad1282ecbcfb6ece24ed1f8296d197b95396e86cfcb7e]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:f56b1c155dde979a44879da1b0679d0af7ce7d54c4f042cbe4e47b0ab226f9d9
criteria: [DRIVE-20, DRIVE-17, CLI-4]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:28Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_labels_each_finding_with_its_owning_change for TC-cli-audit-attribution-labels-other-findings: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:28Z. The raw log stays in the machine-local store.
