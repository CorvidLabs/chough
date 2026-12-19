---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-next-read-bound-93004c
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact next_reads_the_audit_only_when_another_change_is_open for TC-cli-audit-attribution-next-read-bound: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-next-read-bound]
case_digest: [8e741303c4460cbd5414156f45deb47832004a0230c6d0f9ba329ccdaa3fb491]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - audit
  - "--"
  - "--exact"
  - next_reads_the_audit_only_when_another_change_is_open
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 51b97d5369aa0c11a01aeb08b043fb3614ecc19e
content: ff437b6ecda309e5445708d6cc110e8198f79d643212454e35901eb53c2e2c88
environment: local-macos-arm64
fingerprint: sha256:cd2d53838a8a2f34dfb410faba7769064b2a04f2af6200ed9d0167dde3427ba2
criteria: [DRIVE-17]
requirements: [REQ-cli-086]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T19:03:01Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact next_reads_the_audit_only_when_another_change_is_open for TC-cli-audit-attribution-next-read-bound: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 51b97d5369aa, observed 2026-12-19T19:03:01Z. The raw log stays in the machine-local store.
