---
kind: evidence
id: 2026-12-21-tc-cli-forward-move-replaces-the-agents-next-action-caf43f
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
duration_seconds: 1
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:5c777bd5de4e08421325722f66684f933ffacafec7f1fed6c15581aca93a00e7
criteria: [LIFE-4]
requirements: [REQ-cli-021]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:57:02Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_stage_move_replaces_a_next_action_the_agent_wrote for TC-cli-forward-move-replaces-the-agents-next-action: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:57:02Z. The raw log stays in the machine-local store.
