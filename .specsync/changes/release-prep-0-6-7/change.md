---
id: release-prep-0-6-7
state: verifying
type: documentation
base_commit: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
---

# Release-prep-0-6-7

## Intent

release-prep-0-6-7

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo.toml and Cargo.lock say 0.6.7; CHANGELOG.md has ## [0.6.7] - 2026-12-18 with all 12 changelog.d fragments assembled and [0.6.7] tag link at bottom; changelog.d/ is empty; cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked, cargo package --list --locked, cargo publish --dry-run --locked, and fledge run release-check all pass; nothing is tagged or published.

## No-spec Rationale

A patch release preparation changes no canonical spec text: it bumps Cargo.toml and Cargo.lock to 0.6.7, assembles the 12 already-merged changelog.d fragments into CHANGELOG.md dated 2026-12-18, and rebuilds the generated knowledge index and journal feed.
