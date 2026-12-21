---
kind: evidence
id: 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-forward-move-replaces-the-agents-next-action]
case_digest: [0b44ced9f6bc08a675a2f71a5ee37eda5e3a6ec74fc1d2ad777b523eab8178de]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_stage_move_replaces_a_next_action_the_agent_wrote
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:ad3f8cdf791259ff0028831e1ac8e105c3217065f1763a67e793b5822e617f0e
criteria: [LIFE-4]
requirements: [REQ-cli-021]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:47Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:47Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_stage_move_replaces_a_next_action_the_agent_wrote stdout ----
- thread 'a_stage_move_replaces_a_next_action_the_agent_wrote' (2358405294) panicked at tests/without_specsync.rs:329:5:
- assertion `left == right` failed
-   left: String("SYNTHETIC: confirm the intent")
-  right: "Continue design"
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.69s
