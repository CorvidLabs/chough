---
kind: evidence
id: 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-60ba7c
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: passed (exit 0, tests run 1)."
result: passed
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
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:9323cf07afda41d5a9ee3ce3d1cfa7134bf7120202448a9e6b904ec28fb28fac
criteria: [LIFE-4]
requirements: [REQ-cli-021]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:29Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:29Z. The raw log stays in the machine-local store.
