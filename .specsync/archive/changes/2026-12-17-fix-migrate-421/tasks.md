---
change: fix-migrate-421
artifact: tasks
---

# Tasks

- [x] Open Chough session and native `--no-spec-change` change `fix-migrate-421`
- [x] Cherry-pick `d0c1dc90` (`src/skill.rs` and `tests/migrate.rs`)
- [x] Add `changelog.d/2026-12-17-fix-migrate-421.md`
- [x] Verify with `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test migrate --test skill_releases`

Post-verification steps (plain text):
- Run `specsync change review fix-migrate-421 --reviewer antigravity-agent --verdict pass` and `chough change ship fix-migrate-421`.
- Clean up archived session via `chough doctor --fix --session 2026-12-17-fix-migrate-421` and verify `chough doctor` exits 0.
- Push `fix/migrate-symlink-skills` and open PR referencing `Fixes #421`.
