---
change: fix-508-withdrawn-gate
artifact: testing
---

# Testing

- Add regression test in `tests/checkpoint.rs` verifying `chough checkpoint --clear-awaiting-human` marks each `gate-closed` Timeline entry with ` (withdrawn)` and `  - withdrawn: cleared with --clear-awaiting-human`, and records no `relayed_by`.
- Update raw Markdown Timeline assertion in `tests/cli.rs` for the ` (withdrawn)` suffix on `--clear-awaiting-human`.
- Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked --bin chough`, and `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test checkpoint --test relay --test gates --test sessions --test stages --test doctor --test timing --test cli`.
