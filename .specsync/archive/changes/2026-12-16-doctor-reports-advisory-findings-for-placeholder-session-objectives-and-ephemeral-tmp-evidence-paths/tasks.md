---
change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
artifact: tasks
---

# Tasks

- [x] Add red-first tests in `tests/doctor.rs` for `placeholder_objective` and `ephemeral_tmp_path` advisory findings
- [x] Implement `placeholder_objective_findings` and `ephemeral_tmp_path_findings` in `src/doctor.rs`
- [x] Add case file `.chough/cases/cli.doctor-advisory-checks.cases.toml` and changelog fragment `changelog.d/2026-12-16-doctor-advisory-checks.md`
- [x] Run `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test doctor`
