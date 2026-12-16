---
change: surface-fork-seam-question-and-worker-report-command-on-ungated-plan-sessions
artifact: tasks
---

# Tasks

- [x] Add red-first test in `tests/stages.rs` verifying the fork seam question at `plan` and worker-report stderr line on `plan -> build` for an ungated / `--no-native-change` session
- [x] Remove the `session.native_change.is_some()` restriction in `src/stage.rs` (`assess` and `forward_step`)
- [x] Add case file `.chough/cases/cli.fork-advisory-ungated.cases.toml` and changelog fragment `changelog.d/2026-12-16-fork-advisory-ungated.md`
- [x] Run `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test stages`
