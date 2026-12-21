---
kind: evidence
id: 2026-12-21-tc-records-specsync-actor-missing
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-specsync-actor-missing]
case_digest: [27ec9e226d68413c1b6fa2de39427ac026f9567d3e8a68b4689d76d12440cbaf]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_native_step_as_a_person_without_a_specsync_actor_is_refused
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:a4472722ee4988f32698aa268e14c7e0917def1e4e83be4f39724067be808f8c
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:53Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:53Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_native_step_as_a_person_without_a_specsync_actor_is_refused stdout ----
- thread 'a_native_step_as_a_person_without_a_specsync_actor_is_refused' (2358407349) panicked at tests/without_specsync.rs:195:5:
- Error: refused:identity-file-invalid: the identity file .chough/local/identity.toml is not valid: missing field `specsync_actor`; nothing ran or was written.
- Give each person as [[human]] with name, aliases (optional) and specsync_actor.
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.87s
