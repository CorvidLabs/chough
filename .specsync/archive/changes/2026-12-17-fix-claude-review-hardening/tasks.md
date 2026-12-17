---
change: fix-claude-review-hardening
artifact: tasks
---

# Tasks

- [x] Add `v0.6.6` `references/stages.md` digest to `KNOWN_PREVIOUS` and `RELEASED_0_6_6` in `src/skill.rs`.
- [x] Tighten `decision_already_approved` in `src/stage.rs` (latest entry, actor, current delta digests, note) and update caller in `src/checkpoint.rs`; add regression test in `tests/relay.rs`.
- [x] Anchor `note_matches_decision` fallback in `src/stage.rs`.
- [x] Guard `pid_alive` against `pid_t` overflow and restrict `temp_pid` in `src/doctor.rs`; add regression tests in `tests/doctor.rs`.
- [x] Fall back to parsed raw module in `src/ready.rs::requirement_owner`; add regression test in `tests/ready.rs`.
- [x] Add changelog fragment `changelog.d/2026-12-17-fix-claude-review-hardening.md`.
- [x] Verify `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and test suites.
