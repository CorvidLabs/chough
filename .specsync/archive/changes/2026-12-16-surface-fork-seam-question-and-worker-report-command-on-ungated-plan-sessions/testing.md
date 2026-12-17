---
change: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
artifact: testing
---

# Testing

- Integration test `ungated_plan_surfaces_fork_seam_and_worker_report_advisory` in `tests/stages.rs`.
- Case file `.chough/cases/cli.fork-advisory-ungated.cases.toml` bound to `REQ-cli-078` and `DISC-1`.
- Full `tests/stages.rs` and `cargo clippy --locked --all-targets -- -D warnings`.
