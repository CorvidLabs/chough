---
kind: evidence
id: 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses-f59e2d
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
duration_seconds: 1
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 9ab9a7f4ce219feb0b2b67b9a330a74781374a068288c584cc4ccf75b67de8cf
environment: local-macos-arm64
fingerprint: sha256:1cce3328f4a49e556f58f19f81869b556e18f0efdcca42fb98fd7d530b0a28b2
criteria: [DRIVE-3]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:05:31Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:05:31Z. The raw log stays in the machine-local store.
