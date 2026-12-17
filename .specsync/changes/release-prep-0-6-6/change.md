---
id: release-prep-0-6-6
state: verifying
type: documentation
base_commit: d4300479f36a99ac473411a4853bc4f3a9135e2e
---

# Release-prep-0-6-6

## Intent

release-prep-0-6-6

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo.toml and Cargo.lock say 0.6.6; CHANGELOG.md has ## [0.6.6] - 2026-12-17 with all 20 changelog.d fragments assembled and [0.6.6] tag link at bottom; changelog.d/ is empty; cargo test --locked, cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo package --list --locked, cargo publish --dry-run --locked, and fledge run release-check all pass; nothing is tagged or published.

## No-spec Rationale

A patch release preparation changes no canonical spec text: it bumps Cargo.toml and Cargo.lock to 0.6.6, assembles the 20 already-merged changelog.d fragments into CHANGELOG.md dated 2026-12-17, and rebuilds the generated knowledge index and journal feed.
