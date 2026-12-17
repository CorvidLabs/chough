# Tasks: fix-488

- [x] Add failing regression test in `tests/sessions.rs` for #488
- [x] Update `archive()` and `unheld_files()` in `src/sessions.rs` and `move_screenshots_at_finish()` in `src/evidence.rs`
- [x] Add case file `.chough/cases/history.session-close-evidence.cases.toml` and changelog fragment `changelog.d/2026-12-17-fix-488.md`
- [x] Verify full `cargo test`, `fledge run fmt`, `fledge run lint`, and `chough doctor`
