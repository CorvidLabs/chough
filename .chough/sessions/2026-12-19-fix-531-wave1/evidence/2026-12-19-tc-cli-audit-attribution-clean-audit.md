---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-clean-audit
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_for_a_clean_audit for TC-cli-audit-attribution-clean-audit: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-clean-audit]
case_digest: [01c133e0c7af12473d980cce728bea4f36b22b7756b1bbc1838aec66e58c61d8]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:40b18976c8d21e5644350fc2c882d7e212c720b275cdc4e8d995dbcfc7c465f4
criteria: [DRIVE-20]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:30Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_for_a_clean_audit for TC-cli-audit-attribution-clean-audit: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:30Z. The raw log stays in the machine-local store.
