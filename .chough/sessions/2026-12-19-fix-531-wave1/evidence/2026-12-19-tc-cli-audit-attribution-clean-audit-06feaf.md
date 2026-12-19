---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-clean-audit-06feaf
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_for_a_clean_audit for TC-cli-audit-attribution-clean-audit: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-clean-audit]
case_digest: [074110e650296e74e3e909d25ca7eb0629080877bb0340222f69b528795a75d8]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - change_audit_adds_no_attribution_for_a_clean_audit
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:83f0144199c4f7ffb63156d386d7c7d0616405e395270e0fcbaa52735d838562
criteria: [DRIVE-20]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:02:56Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_for_a_clean_audit for TC-cli-audit-attribution-clean-audit: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:02:56Z. The raw log stays in the machine-local store.
