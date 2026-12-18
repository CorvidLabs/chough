# Lesson bundle: release-prep-0-6-7

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Release-prep-0-6-7
- **Kind**: Documentation
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, changelog.d, knowledge/index.md, knowledge/journal/feed.xml
- **Acceptance**: Cargo.toml and Cargo.lock say 0.6.7; CHANGELOG.md has ## [0.6.7] - 2026-12-18 with all 12 changelog.d fragments assembled and [0.6.7] tag link at bottom; changelog.d/ is empty; cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked, cargo package --list --locked, cargo publish --dry-run --locked, and fledge run release-check all pass; nothing is tagged or published.

## Evidence

- Verification commit: `ed290cd1f3c716b0a904cad960fef14a2d73839e`
- Base commit: `1d0f3179ddf15ac24b9fd1218ad44e7630109c3e`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Main at `1d0f3179` holds 12 merged changes with fragments in `changelog.d/` since `v0.6.6`.
This change prepares the `0.6.7` release-prep pull request per `docs/releasing.md` (version bump in `Cargo.toml` and `Cargo.lock`, assembling all 12 `changelog.d/` fragments into `CHANGELOG.md` dated `2026-12-18`, verifying fmt/clippy/tests/package/publish dry-run, and rebuilding `knowledge/index.md` and `knowledge/journal/feed.xml` after archival).

Out of scope: merging the PR, tagging `v0.6.7`, running `cargo publish`, creating the GitHub release, clean-install observation, and updating the roadmap delivered table (those remain human decisions after merge).

## From the change's design.md

# Design

No behavioral, API, or spec changes. Standard patch release preparation following `docs/releasing.md`:
1. Bump `Cargo.toml` package version from `0.6.6` to `0.6.7` and update `Cargo.lock`.
2. Assemble all 12 `changelog.d/` fragments into `CHANGELOG.md` for `0.6.7` dated `2026-12-18`, removing the consumed fragments, and add the `[0.6.7]` release tag link above `[0.6.6]`.
3. Run verification (`cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo package --list --locked`, `cargo publish --dry-run --locked`).
4. Close and archive the change and session, then run `fledge run release-check`, commit the rebuilt `knowledge/index.md` and `knowledge/journal/feed.xml`, and verify `fledge run release-check` exits 0 cleanly.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
