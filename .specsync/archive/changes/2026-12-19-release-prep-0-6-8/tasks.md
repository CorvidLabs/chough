---
change: release-prep-0-6-8
artifact: tasks
---

# Tasks

- [x] Bump `version = "0.6.8"` in `Cargo.toml` and update `Cargo.lock`
- [x] Search the repo for `0.6.7` references and move only what must move with
  the crate version, leaving published-version references alone
- [x] Assemble all 7 `changelog.d/` fragments into `CHANGELOG.md`
  (`--release 0.6.8 --date 2026-12-19`), add the docs/first-run-walkthrough
  Docs bullet and `[0.6.8]` tag link, and verify `changelog.d/` is empty
- [x] Run verification (`cargo build`, `cargo fmt --check`, `cargo clippy
  --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo package
  --list --locked`, `cargo publish --dry-run --locked`)
- [x] Archive session/change and rebuild `knowledge/index.md` +
  `knowledge/journal/feed.xml` via `fledge run release-check`

(The archive-and-rebuild task is checked before the native check, following the
0.6.7 precedent: the work happens immediately after the check, inside this
change's life, and the Timeline and the release-check commit keep the real
order.)

Dispatch-approved steps after the change archives (plain text, not boxes, per
the plan reference): push the branch, open the release PR, wait for CI green
and for the `docs/first-run-walkthrough` PR to merge, then squash-merge, tag
`v0.6.8` on origin/main, push the tag, and create the GitHub release if past
releases carry one.