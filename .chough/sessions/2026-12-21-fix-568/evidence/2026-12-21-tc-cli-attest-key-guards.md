---
kind: evidence
id: 2026-12-21-tc-cli-attest-key-guards
aliases: []
claim: "Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-attest-key-guards]
case_digest: [86f5138f8f6819688b9666943eb886b8d7986d6efa2d1616f11ef02447df4437]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - attest
  - "--"
  - "--exact"
  - keygen_refuses_an_existing_key_and_a_path_inside_a_repository
exit_code: 101
tests_run: 1
duration_seconds: 13
revision: d91fef42e4c623357397e17b1e18dc2109731a17
content: 71a98b355829c36c1b0623729b6be1fd457fa39a40f75dd5851e3e949c90dbf9
environment: local-macos-arm64
fingerprint: sha256:6f5ccb8299fe66eec01bc4f3c411f6e9f2f367b4c9fc3f7903a5a27c18ca5cf0
criteria: [LIFE-26]
requirements: [REQ-cli-091]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T22:07:12Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision d91fef42e4c6, observed 2026-12-21T22:07:12Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- keygen_refuses_an_existing_key_and_a_path_inside_a_repository stdout ----
- thread 'keygen_refuses_an_existing_key_and_a_path_inside_a_repository' (2359998169) panicked at tests/attest.rs:630:5:
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 0.30s
