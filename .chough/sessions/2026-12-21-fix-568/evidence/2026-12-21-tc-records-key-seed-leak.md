---
kind: evidence
id: 2026-12-21-tc-records-key-seed-leak
aliases: []
claim: "Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: d91fef42e4c623357397e17b1e18dc2109731a17
content: 71a98b355829c36c1b0623729b6be1fd457fa39a40f75dd5851e3e949c90dbf9
environment: local-macos-arm64
fingerprint: sha256:1c24a4132d0a7d3624a577149833dc39baa2d264131ca942097c6b9f274a04d1
criteria: [LIFE-26]
requirements: [REQ-records-006]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T22:07:15Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision d91fef42e4c6, observed 2026-12-21T22:07:15Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_key_seed_is_refused_as_a_leak_and_redacted_under_redact stdout ----
- thread 'a_key_seed_is_refused_as_a_leak_and_redacted_under_redact' (2359998619) panicked at tests/common/mod.rs:180:9:
- ["checkpoint", "--next-action", "SYNTHETIC: key file holds \"seed_hex\": \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\""] unexpectedly succeeded: {
-   "checkpoint": {
-     "awaiting_human": [],
-     "blockers": [],
-     "bugs": [],
-     "completed": [],
-     "decisions": [],
-     "intent_scope": "LIFE",
-     "modules": [
-       "cli"
-     ],
-     "native_change": null,
-     "next_action": "SYNTHETIC: key file holds \"seed_hex\": \"0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef\"",
-     "objective": "Ship a focused change",
-     "observations": [],
-     "open_questions": [],
-     "references": {
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.54s
