# Lesson bundle: release-prep-0-6-6

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Release-prep-0-6-6
- **Kind**: Documentation
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, changelog.d, knowledge/index.md, knowledge/journal/feed.xml
- **Acceptance**: Cargo.toml and Cargo.lock say 0.6.6; CHANGELOG.md has ## [0.6.6] - 2026-12-17 with all 20 changelog.d fragments assembled and [0.6.6] tag link at bottom; changelog.d/ is empty; cargo test --locked, cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo package --list --locked, cargo publish --dry-run --locked, and fledge run release-check all pass; nothing is tagged or published.

## Evidence

- Verification commit: `8cf76d06500967d2a952e010029beeaf07d52048`
- Base commit: `d4300479f36a99ac473411a4853bc4f3a9135e2e`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Main at `d4300479` holds 20 merged changes with fragments in `changelog.d/` since `v0.6.5`.
This change prepares the `0.6.6` release-prep pull request per `docs/releasing.md` (version bump in `Cargo.toml` and `Cargo.lock`, assembling all 20 `changelog.d/` fragments into `CHANGELOG.md` dated `2026-12-17`, verifying package/publish dry-run/tests/fmt/clippy, and rebuilding `knowledge/index.md` and `knowledge/journal/feed.xml` after archival).

Out of scope: merging the PR, tagging `v0.6.6`, running `cargo publish`, creating the GitHub release, clean-install observation, and updating the roadmap delivered table (those remain human decisions after merge).

## From the change's design.md

# Design

No behavioral, API, or spec changes. Standard patch release preparation following `docs/releasing.md`:
1. Bump `Cargo.toml` package version from `0.6.5` to `0.6.6` and update `Cargo.lock`.
2. Assemble all 20 `changelog.d/` fragments into `CHANGELOG.md` for `0.6.6` dated `2026-12-17`, removing the consumed fragments.
3. Run full verification (`cargo test --locked`, `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo package --list --locked`, `cargo publish --dry-run --locked`).
4. Close and archive the change and session, then run `fledge run release-check`, commit the rebuilt `knowledge/index.md` and `knowledge/journal/feed.xml`, and verify `fledge run release-check` exits 0 cleanly.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
