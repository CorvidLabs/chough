---
change: release-prep-for-chough-0-8-0-version-bump-changelog-and-readme-docs
artifact: plan
---

# Plan

## Approach

1. Bump `Cargo.toml` and `Cargo.lock` to `0.8.0`.
2. Assemble `## [0.8.0] - 2026-12-21` in `CHANGELOG.md` with its release link and remove already-released `changelog.d/*.md` fragments.
3. Update `README.md` (table version `0.8.0` + `chough attest` subsection embedding `docs/diagrams/attest.svg`), `docs/architecture.md` (embed `diagrams/attest.svg`), `docs/verification.md` (add `attest.mmd` / `attest.svg` row), and `docs/ci.md:78` (clean up sentence fragment).
4. Rebuild `knowledge/index.md` and `knowledge/journal/feed.xml` via `chough library index` and verify `fledge run release-check`.

## Out of scope

- Tagging `v0.8.0`, running `cargo publish`, or creating the GitHub release (performed after this PR merges on green `main`).

## Steps

1. Bump crate version and assemble changelog.
2. Update README and Mermaid documentation references.
3. Rebuild knowledge index and verify `tests/docs.rs`, `tests/package.rs`, `tests/skill_releases.rs`, and `cargo package --list --locked`.

## Risks

- None; release metadata and documentation only.

## Constraints consulted

- FLOW-18: keep README, docs, Mermaid diagrams, and release metadata synchronized.
