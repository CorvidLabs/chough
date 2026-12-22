# Lesson bundle: fix-584

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 584
- **Kind**: BugFix
- **Specs**: cli, history, records
- **Paths**: src/records.rs, src/change.rs, src/ready.rs, src/doctor.rs, src/sessions.rs, src/evidence.rs, src/migrate.rs, src/native.rs, src/gates.rs, tests/common/mod.rs, tests/change.rs, tests/ready.rs, tests/doctor.rs, tests/sessions.rs, tests/gates.rs, tests/migrate.rs, .chough/cases/cli.subdirectory-git-paths.cases.toml, .chough/cases/history.subdirectory-git-paths.cases.toml, .chough/cases/records.subdirectory-git-paths.cases.toml, changelog.d/2026-12-22-fix-584.md
- **Acceptance**: In a project in a subdirectory of its Git repository, change ship, change check, change ready, gate list, doctor and next decide as they do at the top level, and the regression tests for each fail without the fix.

## Evidence

- Verification commit: `2380883fd299d7bad215d5b0c680439d8b3a5a31`
- Base commit: `3f1fd90d511562f29aa47f6496c876b604a4a586`
- Verified by: `specsync check --spec cli --spec history --spec records`

## From the change's context.md

# Context

Issue #584: two projects in subfolders of one repository could not ship with Chough 0.9.0. `change ship` always refused, `change check` refused for the change's own files, and `doctor --fix` never finished an archive.

Git gives some paths from the top of the repository and reads `<commit>:<path>` from there. Chough compared both with paths from the project. DRIVE-18 already promises that Chough works in a subdirectory, and REQ-cli-056 covers only the evidence snapshot.

## From the change's design.md

# Design

- `<commit>:./<path>` makes Git read the path from the project. At the top level it means the same as before.
- `git diff --relative` and `git log --relative` list only the project's files, named from it. `change ready` and the branch's session use them.
- Where a file outside the project still matters, as in `change check` and the gate summary, `records::from_project` turns Git's path into the project's, with `../` for a file outside.
- `change check` still refuses for an uncommitted file elsewhere in the repository, because the materialize commit would carry it.

## From the change's testing.md

# Testing

Each new test reruns an existing test with its project in `app/` of the repository, or checks one symptom from #584. Each fails on the source before the fix.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-093 | `tests/change.rs` `ship_runs_in_a_subdirectory`, `tests/change.rs` `ship_refuses_a_corrupt_history_in_a_subdirectory`, `tests/change.rs` `change_check_reads_its_own_files_in_a_subdirectory`, `tests/ready.rs` `ready_reads_declared_paths_in_a_subdirectory`, `tests/gates.rs` `gate_summary_leaves_records_out_in_a_subdirectory`, `tests/doctor.rs` `doctor_reports_a_rewritten_timeline_in_a_subdirectory`, `tests/sessions.rs` `feature_branch_picks_up_its_session_in_a_subdirectory` |
| REQ-history-018 | `tests/doctor.rs` `doctor_finishes_an_archive_in_a_subdirectory` |
| REQ-records-019 | `tests/migrate.rs` `an_edited_committed_receipt_is_refused_in_a_subdirectory` |

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
- `specs/records/context.md`
