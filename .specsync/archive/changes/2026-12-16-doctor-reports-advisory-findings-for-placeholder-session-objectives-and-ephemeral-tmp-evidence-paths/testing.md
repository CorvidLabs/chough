---
change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
artifact: testing
---

# Testing

- Integration tests in `tests/doctor.rs`:
  - `doctor_reports_advisory_placeholder_objective_and_exits_zero`
  - `doctor_reports_advisory_ephemeral_tmp_path_and_exits_zero`
- Case file `.chough/cases/cli.doctor-advisory-checks.cases.toml` bound to `REQ-cli-079` and `DRIVE-24`.
- Full `tests/doctor.rs` and `cargo clippy --locked --all-targets -- -D warnings`.
