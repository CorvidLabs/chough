---
kind: evidence
id: 2026-12-21-tc-cli-an-unreadable-change-folder-tree-refuses
aliases: []
claim: "Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 9ab9a7f4ce219feb0b2b67b9a330a74781374a068288c584cc4ccf75b67de8cf
environment: local-macos-arm64
fingerprint: sha256:ebcccfed608a5eb2e6852e445f9a8913005fde5074d3fb25bf203ae4adcf6e70
criteria: [DRIVE-3]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:05:02Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:05:02Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- an_unreadable_change_folder_tree_is_never_read_as_absent stdout ----
- thread 'an_unreadable_change_folder_tree_is_never_read_as_absent' (2350185345) panicked at tests/common/mod.rs:169:9:
- ["checkpoint", "--native-change", "a5"] failed: Error: refused:session-not-open: CHOUGH_SESSION names 2026-12-21-fix-411, which is not an open session (no session 2026-12-21-fix-411); run `chough session list` for the open ones; nothing was written
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.44s
