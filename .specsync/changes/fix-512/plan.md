---
change: fix-512
artifact: plan
---

# Plan

## Approach

Update `skills/chough-workflow/references/checkpoint.md` and its installed copy `.agents/skills/chough-workflow/references/checkpoint.md` with the concise guidance for explicit `--holds` (`refused:gate-holds-unstated`), `chough checkpoint --move-gate`, and `Stage lag:` in `chough next`. Record the previous released digest (`9bb532bfb2ffd1226d65a768e8cea9361fa302dbe19e124a17344714b86e8e76`, v0.6.7) in `src/skill.rs` `KNOWN_PREVIOUS`, update `current_bundle_sha256["references/checkpoint.md"]` in `tests/fixtures/skill-releases/manifest.json`, update `MANIFEST_SHA256` in `tests/skill_releases.rs`, and add `changelog.d/2026-12-18-fix-512.md`.

## Out of scope

- Any CLI behavior changes (already shipped in #513 / #506).
- Any changes to canonical specs under `specs/` or pinned historical release blobs.

## Steps

1. Update `skills/chough-workflow/references/checkpoint.md` and `.agents/skills/chough-workflow/references/checkpoint.md`.
2. Add the previous v0.6.7 digest of `references/checkpoint.md` to `KNOWN_PREVIOUS` in `src/skill.rs`.
3. Update `tests/fixtures/skill-releases/manifest.json` and `MANIFEST_SHA256` in `tests/skill_releases.rs`.
4. Add `changelog.d/2026-12-18-fix-512.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test skill_releases --test cli --test checkpoint`.

## Risks

- Forgetting to update `KNOWN_PREVIOUS` would cause pristine v0.6.7 installs of `references/checkpoint.md` to be misclassified as edited instead of `known-outdated`. Mitigated by adding the exact previous SHA-256 and verifying with `skill_releases` and `cli` tests.

## Constraints consulted

None.
