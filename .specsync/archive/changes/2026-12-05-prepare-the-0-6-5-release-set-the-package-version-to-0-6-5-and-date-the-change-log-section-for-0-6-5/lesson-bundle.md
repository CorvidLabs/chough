# Lesson bundle: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
- **Kind**: Documentation
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, knowledge/index.md, knowledge/journal/feed.xml, README.md
- **Acceptance**: Cargo.toml and Cargo.lock say 0.6.5; CHANGELOG.md has a 0.6.5 section dated 2026-12-05 with the REQ-cli-073 delta-parser fix (#456), the leak-guard absolute-path fix (#454) and the archive housekeeping (#455), and its release link; fledge run release-check passes; cargo build --locked and cargo test --locked pass. Nothing is tagged or published.

## Evidence

- Verification commit: `17226488465e60c7db9142426736838c575e8bef`
- Base commit: `d15e56f774a30e61ee72f4a52f76b212ca35fedc`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Three changes are unreleased on main since 0.6.4 (2026-11-27): the delta
requirement-ID parser fix (#456, REQ-cli-073 — SpecSync's canonical
title-case operation headings were refused, found live in tob), the
leak-guard fix for absolute paths (#454), and archive housekeeping (#455).
CI is green at merge commit d15e56f7 (CI 9m40s, labels, CodeQL,
2026-12-05). Per LIFE-25 a weekly 0.x release ships from main when CI is
green; the agent prepares, Leif publishes. Leif asked for the 0.6.5 prep on
2026-12-05 in chat.

## From the change's design.md

# Design

No design surface: a patch release is version metadata (Cargo.toml 0.6.5 +
Cargo.lock refresh), a dated CHANGELOG.md section for already-merged work,
and the rebuilt generated knowledge index. The procedure is fixed by
docs/releasing.md steps 1-4; the human steps 5-7 stay with Leif (LIFE-25).

## From the change's testing.md

# Testing

Structural checks (no product behavior change — version bump + record
assembly):

- `cargo test --locked` at 0.6.5 — all suites pass.
- `chough library index --check` — exit 0, index current.
- `fledge run release-check` — exit 0.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
