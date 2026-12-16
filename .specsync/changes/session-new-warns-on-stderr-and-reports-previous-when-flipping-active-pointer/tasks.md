---
change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
artifact: tasks
---

# Tasks

- [x] Add red-first integration test in `tests/sessions.rs` pinning stderr warning and JSON `previous` when `chough session new` flips an active pointer, and silence/omission when no prior session is active
- [x] Update `create` and `SessionCommand::New` in `src/sessions.rs`
- [x] Add case file `.chough/cases/history.session-new-warning.cases.toml` and changelog fragment `changelog.d/2026-12-16-session-new-pointer-warning.md`
- [x] Run `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test sessions --test session_pin`
