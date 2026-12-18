---
change: release-prep-0-6-7
artifact: design
---

# Design

No behavioral, API, or spec changes. Standard patch release preparation following `docs/releasing.md`:
1. Bump `Cargo.toml` package version from `0.6.6` to `0.6.7` and update `Cargo.lock`.
2. Assemble all 12 `changelog.d/` fragments into `CHANGELOG.md` for `0.6.7` dated `2026-12-18`, removing the consumed fragments, and add the `[0.6.7]` release tag link above `[0.6.6]`.
3. Run verification (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo package --list --locked`, `cargo publish --dry-run --locked`).
4. Close and archive the change and session, then run `fledge run release-check`, commit the rebuilt `knowledge/index.md` and `knowledge/journal/feed.xml`, and verify `fledge run release-check` exits 0 cleanly.
