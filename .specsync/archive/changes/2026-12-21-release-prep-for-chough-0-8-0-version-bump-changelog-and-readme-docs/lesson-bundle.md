# Lesson bundle: release-prep-for-chough-0-8-0-version-bump-changelog-and-readme-docs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Release prep for chough 0.8.0 version bump changelog and README docs
- **Kind**: Operations
- **Paths**: Cargo.toml, Cargo.lock, CHANGELOG.md, README.md, docs/architecture.md, docs/ci.md, docs/verification.md, knowledge/index.md, knowledge/journal/feed.xml
- **Acceptance**: Cargo.toml and Cargo.lock are at 0.8.0, CHANGELOG.md has 0.8.0, README.md documents chough attest with its Mermaid SVG, and tests/docs + tests/package + release-check pass

## Evidence

- Verification commit: `d891a24fb38bc36f1eb6b568c3858aaaeb2dc8bd`
- Base commit: `e1737c9428fccc54961b94cd10cbfbb7aea6538e`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

## Problem

Chough 0.8.0 adds cryptographic delegated human approvals and tamper-checked commit attestations (`chough attest`, PR #558) and pins SpecSync to `6.4.4` with single-shard `SpecSync Archive (1/1)` (PR #559). The crate version, `CHANGELOG.md`, `README.md` (`chough attest` section + `attest.svg`), `docs/architecture.md`, `docs/verification.md`, `docs/ci.md`, and `knowledge/` index need to be prepared before tagging `v0.8.0`.

## Goal

Prepare a clean, verified `release-prep: chough 0.8.0` PR ready to merge and tag `v0.8.0`.

## Non-goals

- Changing CLI behavior or requirement contracts (`--no-spec-change`).

## From the change's design.md

# Design

No visual or behavioral design changes. Release metadata and documentation updates follow the established `0.7.0` release-prep layout (`1b5a509f`) and existing Mermaid SVG embedding convention in `README.md` and `docs/architecture.md`.

## From the change's testing.md

# Testing

## Verification plan

- `cargo test --offline --test docs` (23/23 passed)
- `cargo test --offline --test package` (38/38 passed)
- `cargo test --offline --test skill_releases` (8/8 passed)
- `cargo package --list --locked`
- `fledge run release-check`

## Acceptance checks

- `Cargo.toml` and `Cargo.lock` declare `0.8.0`.
- `CHANGELOG.md` has `## [0.8.0] - 2026-12-21` and `[0.8.0]` release tag link.
- `README.md` embeds `docs/diagrams/attest.svg` and resolves all relative links/anchors.
- `knowledge/index.md` and `knowledge/journal/feed.xml` match `chough library index --check`.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
