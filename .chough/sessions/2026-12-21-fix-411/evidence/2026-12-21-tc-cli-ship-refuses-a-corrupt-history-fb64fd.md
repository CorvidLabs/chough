---
kind: evidence
id: 2026-12-21-tc-cli-ship-refuses-a-corrupt-history-fb64fd
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_refuses_a_history_with_a_change_both_open_and_archived for TC-cli-ship-refuses-a-corrupt-history: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-refuses-a-corrupt-history]
case_digest: [e910d6ecf129ee761cade6e38e922c38b0af5780f188b4517ac83fed3f4e5fb6]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_refuses_a_history_with_a_change_both_open_and_archived
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 27054d3b1b4ae284f557dacabb7a949bace9540e
content: fd8741c05bc367e7f1ccf2626e8625e5d2b7bc4b861954392e6ca66ea7b1a946
environment: local-macos-arm64
fingerprint: sha256:2c3667eea05a66b48de3a2e160aa4695ad434ec4c5dba732dd95b44b69b28ae9
criteria: [LIFE-21]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:13:10Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_refuses_a_history_with_a_change_both_open_and_archived for TC-cli-ship-refuses-a-corrupt-history: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 27054d3b1b4a, observed 2026-12-21T20:13:10Z. The raw log stays in the machine-local store.
