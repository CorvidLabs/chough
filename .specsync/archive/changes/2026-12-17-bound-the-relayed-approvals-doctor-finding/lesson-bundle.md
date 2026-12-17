# Lesson bundle: bound-the-relayed-approvals-doctor-finding

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Bound the relayed approvals doctor finding
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/doctor.rs, tests/doctor.rs, docs/cli.md, specs/cli/requirements.md, .chough/cases/cli.doctor-relayed-bound.cases.toml, changelog.d/2026-12-17-doctor-relayed-bound.md
- **Acceptance**: chough doctor's relayed_approvals finding keeps an exact total count but lists at most 10 approvals, open-session approvals first and then archived stories newest first, with an omitted count when the list is cut; a tree with at most 10 relayed approvals lists them all; the finding stays advisory, makes no native read and records nothing.

## Evidence

- Verification commit: `bfaefa35dce076558910b4e3887cd2c34a9e70f9`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

On a branch with an open session, `chough doctor` lists every relayed approval in the
tree. In this repository that is about 400 archived approvals, about 73 KB of JSON
(measured at 091fe723 with one open session), which buries every other finding and
makes `doctor` and `doctor --fix` output hard to read for agents with small context.
The count is useful; the full list rarely is, and a reviewer can grep the records for
the marker when they need all of them.

## From the change's design.md

# Design

In `src/doctor.rs`, `relayed_approval_findings` collects approvals as before
(open sessions, then archived stories). Archived stories are walked newest first
(story names start with their date, so a reverse name sort). The finding keeps
`count` as the exact total, lists at most `RELAYED_LIST_LIMIT` (10) approvals in that
order, and adds `omitted` (count minus listed) only when the list is cut. Nothing
else changes: the finding stays advisory, has no fix and makes no native read.

## From the change's testing.md

# Testing

- New integration test `doctor_bounds_the_relayed_approvals_list` in `tests/doctor.rs`.
- Existing `doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding` still passes (two approvals, both listed, no `omitted`).
- Case `TC-cli-doctor-relayed-bound` bound to REQ-cli-075 and FLOW-16.
- Full `tests/doctor.rs`, clippy and fmt.

## Where these lessons go

- `specs/cli/cli.3md`
