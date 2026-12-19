---
id: release-prep-0-6-8
state: verifying
type: documentation
base_commit: 9f166141ccb5afbfe79a7a7dad66a8f3d55715ee
---

# Release-prep-0-6-8

## Intent

release-prep-0-6-8

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo.toml and Cargo.lock say 0.6.8; CHANGELOG.md has ## [0.6.8] - 2026-12-19 with every changelog.d fragment plus a Docs bullet for the docs/first-run-walkthrough PR assembled and a [0.6.8] tag link at bottom; changelog.d/ is empty; cargo build, cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked, cargo package --list --locked, cargo publish --dry-run --locked, and fledge run release-check all pass; the change itself tags and publishes nothing (the post-merge tag and GitHub release are separate dispatch-approved steps).

## No-spec Rationale

A patch release preparation changes no canonical spec text: it bumps Cargo.toml and Cargo.lock to 0.6.8, assembles the 7 already-merged changelog.d fragments plus a Docs bullet for the docs/first-run-walkthrough PR into CHANGELOG.md dated 2026-12-19, and rebuilds the generated knowledge index and journal feed.
