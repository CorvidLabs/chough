---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-no-other-change
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_when_no_other_change_is_open for TC-cli-audit-attribution-no-other-change: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-no-other-change]
case_digest: [da71649b6586a4b2195129aaf99d3d6f24df8d71ee013f2a46f04933cf0a0c0d]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:d3cde4204f51a18a5d2c730a043d12f8bc2f8fe3183fc6036b50f8684eb4c1ad
criteria: [DRIVE-20, DRIVE-17]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:31Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact change_audit_adds_no_attribution_when_no_other_change_is_open for TC-cli-audit-attribution-no-other-change: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:31Z. The raw log stays in the machine-local store.
