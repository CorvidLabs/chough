---
change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
artifact: plan
---

# Plan

## Approach

Add two read-only advisory checks in `src/doctor.rs` (`Kind::PlaceholderObjective` and `Kind::EphemeralTmpPath`) following the exact pattern of `Kind::RelayedApprovals` (`advisory: true`, no-op in `apply_fix`, never causes exit 1, makes no native read).

## Steps

1. Add red-first integration tests in `tests/doctor.rs` covering `placeholder_objective` and `ephemeral_tmp_path`, exit code 0, no-op under `--fix`, and absence on a clean tree.
2. Implement `placeholder_objective_findings` and `ephemeral_tmp_path_findings` in `src/doctor.rs` and wire them into `diagnose` and `apply_fix`.
3. Add case file `.chough/cases/cli.doctor-advisory-checks.cases.toml` and changelog fragment `changelog.d/2026-12-16-doctor-advisory-checks.md`.
4. Verify with `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --test doctor`, and `chough cases run`.

## Out of scope

- Modifying existing session objectives or moving files automatically during `chough doctor --fix`.
- Making either check exit 1 or block stage transitions.
- Scanning archived sessions or files outside `.chough/sessions/`.

## Risks

- False positives on legitimate text mentioning temp directories: mitigated by matching concrete absolute temp prefixes in open session evidence files only, and keeping the finding strictly advisory (exit 0).

## Constraints consulted

- `specs/cli/requirements.md` (`REQ-cli-055`, `REQ-cli-075`): advisory findings never make `chough doctor` exit 1, record no decisions, and make no native read.
