---
change: release-prep-0-6-6
artifact: tasks
---

# Tasks

- [x] Bump `version = "0.6.6"` in `Cargo.toml` and update `Cargo.lock`
- [x] Assemble all 20 `changelog.d/` fragments into `CHANGELOG.md` (`--release 0.6.6 --date 2026-12-17`) and verify `changelog.d/` has no leftover `.md` fragments
- [x] Run full verification (`cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo package --list --locked`, `cargo publish --dry-run --locked`)
- [x] Archive session/change and rebuild `knowledge/index.md` + `knowledge/journal/feed.xml` via `fledge run release-check`
