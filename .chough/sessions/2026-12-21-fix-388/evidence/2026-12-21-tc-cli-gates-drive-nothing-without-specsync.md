---
kind: evidence
id: 2026-12-21-tc-cli-gates-drive-nothing-without-specsync
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-gates-drive-nothing-without-specsync]
case_digest: [5c95582a95f8d1a92315bee5373b9de6c85ea04348f42b54fcb49e8acd26cf71]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human
exit_code: 101
tests_run: 1
duration_seconds: 8
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:452a22b47f1b6c32e9dcf8a33f8a205e040d1e3a41bdc404a5f8c2f45c145d99
criteria: [FLOW-23, LIFE-4]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:35Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:35Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human stdout ----
- thread 'without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human' (2358400127) panicked at tests/without_specsync.rs:93:5:
- assertion `left == right` failed
-   left: Array [Object {"drives": String("approve"), "gate": String("Approve the plan"), "holds": String("plan")}]
-  right: Array [Object {"drives": String("none"), "gate": String("Approve the plan"), "holds": String("plan")}]
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 1.26s
