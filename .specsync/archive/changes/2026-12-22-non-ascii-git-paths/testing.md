---
change: non-ascii-git-paths
artifact: testing
---

# Testing

Four new tests. Each fails on the source before the fix.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-094 | `tests/gates.rs` `gate_summary_reads_file_names_git_would_quote`, `tests/gates.rs` `gate_summary_reads_quoted_file_names_in_a_subdirectory`, `tests/subdirectory.rs` `a_subdirectory_snapshot_sees_edits_to_files_git_would_quote` |
| REQ-history-019 | `tests/sessions.rs` `a_pending_move_of_a_file_git_would_quote_completes_once_committed` |
