---
change: fix-584
artifact: testing
---

# Testing

Each new test reruns an existing test with its project in `app/` of the repository, or checks one symptom from #584. Each fails on the source before the fix.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-093 | `tests/change.rs` `ship_runs_in_a_subdirectory`, `tests/change.rs` `ship_refuses_a_corrupt_history_in_a_subdirectory`, `tests/change.rs` `change_check_reads_its_own_files_in_a_subdirectory`, `tests/ready.rs` `ready_reads_declared_paths_in_a_subdirectory`, `tests/gates.rs` `gate_summary_leaves_records_out_in_a_subdirectory`, `tests/doctor.rs` `doctor_reports_a_rewritten_timeline_in_a_subdirectory`, `tests/sessions.rs` `feature_branch_picks_up_its_session_in_a_subdirectory` |
| REQ-history-018 | `tests/doctor.rs` `doctor_finishes_an_archive_in_a_subdirectory` |
| REQ-records-019 | `tests/migrate.rs` `an_edited_committed_receipt_is_refused_in_a_subdirectory` |
