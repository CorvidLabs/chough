# Lesson bundle: non-ascii-git-paths

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Non ascii git paths
- **Kind**: BugFix
- **Specs**: cli, history
- **Paths**: src/gates.rs, src/evidence.rs, src/sessions.rs, tests/gates.rs, tests/subdirectory.rs, tests/sessions.rs, .chough/cases, changelog.d
- **Acceptance**: A gate summary, the evidence snapshot and the pending archive check read a file name as it is on disk, and the regression test for each fails without the fix

## Evidence

- Verification commit: `b165f857e71ccc4c368ce37abe4b9747c0d19217`
- Base commit: `b67577051a54decb454618674819768c9aa6d931`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

A reviewer of #585 suggested, from reading the code, that a gate summary misreads a name such as `café.rs`. It does, and two other reads had the same fault.

Git puts quotes and escapes around a name with an accent, a tab or a quote in its plain output, and `git status` also quotes a name with a space. Chough compared the quoted text with real paths:

- A gate summary counted a Chough record or journal post with such a name as product work, and showed the escaped name.
- In a project in a subdirectory, evidence was recorded as clean while such a file had uncommitted edits.
- A pending archive move that held such a file stayed pending after it was committed.

## From the change's design.md

# Design

- The four Git calls ask for `-z`, as Chough's other path lists already do. Git then prints each name as it is on disk, with a NUL between names.
- With `-z`, `git diff --numstat` gives a renamed file as two names. The summary shows `old => new`, with both paths in full. Before, Git shortened it, as in `src/{old => new}`.
- `git status` also gets `--no-renames`, so each entry holds one path.

## From the change's testing.md

# Testing

Four new tests. Each fails on the source before the fix.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-094 | `tests/gates.rs` `gate_summary_reads_file_names_git_would_quote`, `tests/gates.rs` `gate_summary_reads_quoted_file_names_in_a_subdirectory`, `tests/subdirectory.rs` `a_subdirectory_snapshot_sees_edits_to_files_git_would_quote` |
| REQ-history-019 | `tests/sessions.rs` `a_pending_move_of_a_file_git_would_quote_completes_once_committed` |

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
