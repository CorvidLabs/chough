---
kind: evidence
id: 2026-12-21-tc-records-no-native-change-closes-a-scope-gate
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-no-native-change-closes-a-scope-gate]
case_digest: [490088eaca89f05c7e4a8d156dfe46c8b6a5e73885ea64a634f67927007ddce6]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_scope_gate_opened_before_no_native_change_closes_with_no_native_step
exit_code: 101
tests_run: 1
duration_seconds: 1
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:32b57ae4bc8a5e05ec5b1cd71e9345ccac2ad6acb6c929d61afd29f43689f104
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:50Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:50Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_scope_gate_opened_before_no_native_change_closes_with_no_native_step stdout ----
- thread 'a_scope_gate_opened_before_no_native_change_closes_with_no_native_step' (2358406163) panicked at tests/without_specsync.rs:167:5:
- assertion `left == right` failed
-   left: String("approve")
-  right: "none"
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 1.12s
