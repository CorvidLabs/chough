---
kind: evidence
id: 2026-12-21-tc-records-key-seed-leak-6bade8
aliases: []
claim: "Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-key-seed-leak]
case_digest: [5baafba017fe194b438af3ea9a92ba05eec3866a8dd536ee45c4cc2d0245a017]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - attest
  - "--"
  - "--exact"
  - a_key_seed_is_refused_as_a_leak_and_redacted_under_redact
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: d91fef42e4c623357397e17b1e18dc2109731a17
content: 3c82f49116912c164894213083a529d5bf777818f09872907a7436fc7e3e5703
environment: local-macos-arm64
fingerprint: sha256:70ea8400761bbf1267d7487cfa248e7f044ec70b010026068f445e2557dcfe03
criteria: [LIFE-26]
requirements: [REQ-records-006]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T22:07:36Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision d91fef42e4c6, observed 2026-12-21T22:07:36Z. The raw log stays in the machine-local store.
