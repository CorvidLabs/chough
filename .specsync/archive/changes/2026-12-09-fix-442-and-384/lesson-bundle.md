# Lesson bundle: fix-442-and-384

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 442 and 384
- **Kind**: BugFix
- **Specs**: cli, records
- **Paths**: src/change.rs, src/main.rs, src/ready.rs, src/stage.rs, src/evidence.rs, src/bugs.rs, tests/change.rs, tests/stages.rs, tests/bugs.rs, tests/cli.rs, tests/ready.rs, tests/next.rs, specs/cli/requirements.md, specs/records/requirements.md, docs/cli.md, changelog.d/2026-12-09-fix-442.md, .chough/cases/cli.fix-442.cases.toml
- **Acceptance**: chough change status shows summary.approval_basis and summary.approval_relayed_by beside approval_valid; chough next and chough change ready say Approved by name, relayed by recorder; after change new, next names checkpoint --native-change for the open change; a fix-pending blocking bug does not send next back to build; cases run references the case; evidence add before the first commit does not print git fatal ambiguous argument HEAD; an absolute in-project artifact is recorded as a project path.

## Evidence

- Verification commit: `c83a6a116b1951e535127cb8e325080192d875ba`
- Base commit: `73ec41b57713f492f26dc00c6997b9cece72ff88`
- Verified by: `specsync check --spec cli --spec records`

## From the change's context.md

# Context

Issues #442 and #384. Show a relayed approval beside approval_valid. Make chough next name the open change, keep a fix-pending bug at test for verification, reference a case run, refuse evidence before the first commit without git's fatal line, and record an in-project absolute artifact as a project path. Leave checkpoint --criterion of an unknown id and pref set required-lane of an undefined lane as they are: help and tests do not require rejection.

## From the change's design.md

# Design

No visual change. The readable line is `Approved by <name>, relayed by <recorder>` for a relayed definition approval, and `Approved by <name> (direct)` otherwise. Status JSON adds summary.approval_basis and summary.approval_relayed_by without rewriting the rest of SpecSync's document.

## From the change's testing.md

# Testing

Each reproduced failure has a test: status_adds_the_approval_basis_beside_approval_valid, an_open_change_is_recorded_instead_of_created_again, a_fix_pending_blocking_bug_is_verified_not_sent_back_to_build, evidence_before_the_first_commit_does_not_print_gits_fatal, an_absolute_artifact_inside_the_project_is_not_external, a_case_run_references_the_case_and_a_failed_run_stops_accept, and a_relayed_approval_is_named_on_the_ready_report. The cases are .chough/cases/cli.fix-442.cases.toml. Dogfood uses the built CLI on a temporary repository and on this change.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-074 | `tests/change.rs` `status_adds_the_approval_basis_beside_approval_valid`; `tests/ready.rs` `a_relayed_approval_is_named_on_the_ready_report`; `tests/stages.rs` `an_open_change_is_recorded_instead_of_created_again`; `tests/bugs.rs` `a_fix_pending_blocking_bug_is_verified_not_sent_back_to_build`; `tests/cli.rs` `a_case_run_references_the_case_and_a_failed_run_stops_accept`, `evidence_before_the_first_commit_does_not_print_gits_fatal`, and `an_absolute_artifact_inside_the_project_is_not_external`. Cases `TC-cli-approval-basis`, `TC-cli-open-change-next`, and `TC-cli-fix-pending-next`. |
| REQ-cli-021 | `tests/stages.rs` `an_open_change_is_recorded_instead_of_created_again` covers the open-change next step this delta adds. |
| REQ-cli-057 | `tests/change.rs` `status_adds_the_approval_basis_beside_approval_valid` covers the status fields this delta adds. |
| REQ-records-005 | `tests/cli.rs` `an_absolute_artifact_inside_the_project_is_not_external` covers the in-project absolute artifact this delta adds. |

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/records/context.md`
