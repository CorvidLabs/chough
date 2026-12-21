---
kind: evidence
id: 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-0a601f
aliases: []
claim: "Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-an-unreadable-change-folder-tree-refuses]
case_digest: [1e6ffce9c44dd49dce72184a679c7212012cbb8970e65fe4a8d97b9e5b38921e]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - an_unreadable_change_folder_tree_is_never_read_as_absent
exit_code: 0
tests_run: 1
duration_seconds: 2
revision: 27054d3b1b4ae284f557dacabb7a949bace9540e
content: fd8741c05bc367e7f1ccf2626e8625e5d2b7bc4b861954392e6ca66ea7b1a946
environment: local-macos-arm64
fingerprint: sha256:a8d01a2eb85c46edd0e4e9b360a332e06d4eb39b15e6f171c48e3e1f7a000769
criteria: [DRIVE-3]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:13:19Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 27054d3b1b4a, observed 2026-12-21T20:13:19Z. The raw log stays in the machine-local store.
