# Lesson bundle: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Doctor reports advisory findings for placeholder session objectives and ephemeral tmp evidence paths
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/doctor.rs, tests/doctor.rs, specs/cli/requirements.md, .chough/cases/cli.doctor-advisory-checks.cases.toml, changelog.d/2026-12-16-doctor-advisory-checks.md
- **Acceptance**: chough doctor reports advisory placeholder_objective findings for open sessions still holding the default placeholder objective and advisory ephemeral_tmp_path findings for open session evidence files referencing ephemeral system temp directories; neither makes doctor exit 1, neither makes a native read, and a clean tree reports neither.

## Evidence

- Verification commit: `3a55d401d1a406005418c85adfde7b3664592a2c`
- Base commit: `cd7447192989a3c98c48f2e87825f171c8da8aaf`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Two concrete 2026-12-16 dogfood lessons:
1. Four snake dogfood sessions left their objective at the default placeholder (`Describe the current objective before beginning work.`), causing `chough stage advance` to derive placeholder journal post filenames at closeout.
2. macOS's daily temp reaper destroyed audit evidence stored in system temp directories. An advisory `chough doctor` check catches both early without breaking existing workflows or exiting 1.

## From the change's design.md

# Design

In `src/doctor.rs`:
- `placeholder_objective_findings(root)`: iterates `sessions::open_ids(root)` (skipping any whose archived story already exists), reads each session, and emits an advisory `Kind::PlaceholderObjective` finding when `session.objective.trim() == sessions::DEFAULT_OBJECTIVE`.
- `ephemeral_tmp_path_findings(root)`: iterates open sessions' `evidence/*.md` files (bounded read via `fs::read_to_string`) and emits an advisory `Kind::EphemeralTmpPath` finding when the file contains an ephemeral system temp prefix (`tmp` root or macOS private `tmp` root).
- Both are included in `apply_fix`'s advisory no-op arm alongside `Kind::RelayedApprovals`, so `chough doctor` exits 0 when only advisory findings exist and `chough doctor --fix` leaves records untouched.

## From the change's testing.md

# Testing

- Integration tests in `tests/doctor.rs`:
  - `doctor_reports_advisory_placeholder_objective_and_exits_zero`
  - `doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero`
- Case file `.chough/cases/cli.doctor-advisory-checks.cases.toml` bound to `REQ-cli-079` and `DRIVE-24`.
- Full `tests/doctor.rs` and `cargo clippy --locked --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
