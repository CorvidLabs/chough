---
change: release-prep-for-chough-0-8-0-version-bump-changelog-and-readme-docs
artifact: testing
---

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
