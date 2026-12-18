---
change: release-prep-0-6-7
artifact: tasks
---

# Tasks

- [x] Bump `version = "0.6.7"` in `Cargo.toml` and update `Cargo.lock`
- [x] Assemble all 12 `changelog.d/` fragments into `CHANGELOG.md` (`--release 0.6.7 --date 2026-12-18`), add `[0.6.7]` tag link, and verify `changelog.d/` is empty
- [x] Run verification (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo package --list --locked`, `cargo publish --dry-run --locked`)
- [x] Archive session/change and rebuild `knowledge/index.md` + `knowledge/journal/feed.xml` via `fledge run release-check`
