---
change: release-prep-0-6-8
artifact: design
---

# Design

No behavioral, API, or spec changes. Standard patch release preparation
following `docs/releasing.md`:

1. Bump `Cargo.toml` package version from `0.6.7` to `0.6.8` and update
   `Cargo.lock`.
2. Assemble all 7 `changelog.d/` fragments into `CHANGELOG.md` for `0.6.8`
   dated `2026-12-19`, removing the consumed fragments, add the Docs bullet for
   the `docs/first-run-walkthrough` PR, and add the `[0.6.8]` release tag link
   above `[0.6.7]`.
3. Search the repo for `0.6.7` references and move only what must move with the
   crate version; published-version references (generated knowledge journal
   posts, `src/skill.rs` tag comments) stay.
4. Run verification (`cargo build`, `cargo fmt --check`, `cargo clippy
   --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo
   package --list --locked`, `cargo publish --dry-run --locked`).
5. Close and archive the change and session, then run `fledge run
   release-check`, commit the rebuilt `knowledge/index.md` and
   `knowledge/journal/feed.xml`, and verify `fledge run release-check` exits 0
   cleanly.