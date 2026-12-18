---
change: fix-510-test-isolation
artifact: tasks
---

# Tasks

- [x] Verify `tests/common/mod.rs` isolates `XDG_CONFIG_HOME` in `Fixture::run`.
- [x] Cherry-pick `991b5ca2` into `tests/change.rs` and `tests/timing.rs`.
- [x] Add `changelog.d/2026-12-18-fix-510-test-isolation.md`.
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test change --test timing`.
