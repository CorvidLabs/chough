---
change: scope-doctor-session-sweep-to-the-named-session
artifact: tasks
---

# Tasks

- Red-first test in `tests/doctor.rs`: two unfinished archives, `--fix --session` finishes only the named one.
- Implement `DoctorArgs::scope` and the filter.
- Update `docs/cli.md` (doctor `--session`).
- Case file `.chough/cases/cli.doctor-fix-session-scope.cases.toml` and changelog fragment.
- `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --test doctor`, `chough cases run`.
