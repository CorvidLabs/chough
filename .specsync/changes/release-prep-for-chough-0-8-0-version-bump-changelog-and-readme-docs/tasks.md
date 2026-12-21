---
change: release-prep-for-chough-0-8-0-version-bump-changelog-and-readme-docs
artifact: tasks
---

# Tasks

- [x] Bump `Cargo.toml` and `Cargo.lock` to `0.8.0`.
- [x] Assemble `0.8.0` entry in `CHANGELOG.md` and clear released `changelog.d/*.md` fragments.
- [x] Update `README.md`, `docs/architecture.md`, `docs/verification.md`, and `docs/ci.md`.
- [x] Rebuild `knowledge/index.md` and `knowledge/journal/feed.xml`.
- [x] Verify `tests/docs.rs`, `tests/package.rs`, `tests/skill_releases.rs`, and `cargo package --list --locked`.
