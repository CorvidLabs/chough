# Lesson bundle: ephemeral-tmp-path-ignores-project-relative-tmp-folders

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Ephemeral tmp path ignores project relative tmp folders
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/doctor.rs, tests/doctor.rs, .chough/cases/cli.doctor-tmp-path-relative.cases.toml, changelog.d/2026-12-17-doctor-tmp-path-relative.md
- **Acceptance**: chough doctor's advisory ephemeral_tmp_path finding fires for an open session evidence file naming an absolute path under the system temp root (tmp at the filesystem root, or macOS's private tmp) and not for a project-relative path whose segments include a tmp folder, such as a tmp folder under the project or under target.

## Evidence

- Verification commit: `6df4061e4d234719059d69a07b0f9cc5b8f7556a`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Found in a fresh-eyes audit of #472 (REQ-cli-079): `ephemeral_tmp_path_findings`
matched the substring "slash tmp slash" anywhere in an evidence file, so a
project-relative path such as a `tmp` folder under the project or under `target`
was reported as an ephemeral system temp path. Reproduced with the 091fe723 build on
a scratch repository: an evidence file naming only relative `tmp` folders produced
the advisory.

## From the change's testing.md

# Testing

- New integration test `doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders`.
- Existing `doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero` still passes.
- Case `TC-cli-doctor-tmp-path-relative` bound to REQ-cli-079 and DRIVE-24.

## Where these lessons go

- `specs/cli/cli.3md`
