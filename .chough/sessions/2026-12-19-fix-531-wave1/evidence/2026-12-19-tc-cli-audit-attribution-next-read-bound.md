---
kind: evidence
id: 2026-12-19-tc-cli-audit-attribution-next-read-bound
aliases: []
claim: "Ran cargo test --locked --test audit -- --exact next_reads_the_audit_only_when_another_change_is_open for TC-cli-audit-attribution-next-read-bound: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-audit-attribution-next-read-bound]
case_digest: [887528f2bdd7a88fe6e939a0fd18a278d7edc5c632fc550b08c7ae7a4659e237]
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
revision: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
content: 7d2b252f8f7066875601765a30625582a27553863813711a44849cce4c0fe535
environment: local-macos-arm64
fingerprint: sha256:29bad3680571c6c1e1313c45ad11b7e16741560628254b34b821be93b2cfc13b
criteria: [DRIVE-17]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:03:35Z
actor:
  - terminal: t26m
---
**Ran cargo test --locked --test audit -- --exact next_reads_the_audit_only_when_another_change_is_open for TC-cli-audit-attribution-next-read-bound: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 26da0a7811c3, observed 2026-12-19T18:03:35Z. The raw log stays in the machine-local store.
