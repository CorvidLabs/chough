---
change: fix-approval-handoffs
artifact: tasks
---

# Tasks

- [x] Cherry-pick `69d15087`, `9ef5e688`, and `afdf43f7`.
- [x] Tighten `decision_already_approved` in `src/stage.rs` to exact field-boundary matching and add regression test in `tests/relay.rs`.
- [x] Prevent duplicate `Next:` lines in `src/change.rs` for `new`/`answer`.
- [x] Add `changelog.d/2026-12-17-fix-approval-handoffs.md`.
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.
