---
id: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
state: verifying
type: documentation
base_commit: d15e56f774a30e61ee72f4a52f76b212ca35fedc
---

# Prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5

## Intent

prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5

## Affected Canonical Specs

- None

## Acceptance Criteria

- Cargo.toml and Cargo.lock say 0.6.5; CHANGELOG.md has a 0.6.5 section dated 2026-12-05 with the REQ-cli-073 delta-parser fix (#456), the leak-guard absolute-path fix (#454) and the archive housekeeping (#455), and its release link; fledge run release-check passes; cargo build --locked and cargo test --locked pass. Nothing is tagged or published.

## No-spec Rationale

A patch release changes no requirement text: the crate version becomes 0.6.5, the 0.6.5 CHANGELOG section dates the already-merged REQ-cli-073 parser fix, the leak-guard path fix and the archive housekeeping, and the generated knowledge index is rebuilt.
