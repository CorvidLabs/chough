---
change: release-prep-0-6-6
artifact: design
---

# Design

No behavioral, API, or spec changes. Standard patch release preparation following `docs/releasing.md`:
1. Bump `Cargo.toml` package version from `0.6.5` to `0.6.6` and update `Cargo.lock`.
2. Assemble all 20 `changelog.d/` fragments into `CHANGELOG.md` for `0.6.6` dated `2026-12-17`, removing the consumed fragments.
3. Run full verification (`cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo package --list --locked`, `cargo publish --dry-run --locked`).
4. Close and archive the change and session, then run `fledge run release-check`, commit the rebuilt `knowledge/index.md` and `knowledge/journal/feed.xml`, and verify `fledge run release-check` exits 0 cleanly.
