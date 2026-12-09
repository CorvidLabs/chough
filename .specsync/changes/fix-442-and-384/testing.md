---
change: fix-442-and-384
artifact: testing
---

# Testing

Each reproduced failure has a test: status_adds_the_approval_basis_beside_approval_valid, an_open_change_is_recorded_instead_of_created_again, a_fix_pending_blocking_bug_is_verified_not_sent_back_to_build, evidence_before_the_first_commit_does_not_print_gits_fatal, an_absolute_artifact_inside_the_project_is_not_external, a_case_run_references_the_case_and_a_failed_run_stops_accept, and a_relayed_approval_is_named_on_the_ready_report. The cases are .chough/cases/cli.fix-442.cases.toml. Dogfood uses the built CLI on a temporary repository and on this change.
