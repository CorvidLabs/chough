# Lesson bundle: fix-512

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 512
- **Kind**: Feature
- **Specs**: cli
- **Paths**: skills/chough-workflow/references/checkpoint.md, .agents/skills/chough-workflow/references/checkpoint.md, src/skill.rs, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs, changelog.d/2026-12-18-fix-512.md
- **Acceptance**: skills/chough-workflow/references/checkpoint.md and .agents/skills/chough-workflow/references/checkpoint.md document explicit --holds (and refused:gate-holds-unstated), --move-gate, and Stage lag:; KNOWN_PREVIOUS records the v0.6.7 checkpoint.md digest; manifest.json and MANIFEST_SHA256 are updated; cargo fmt --check, clippy, and skill_releases/cli/checkpoint tests pass

## Evidence

- Verification commit: `3adb5aab0cf27f8c0b6a7b54ad17a4e675823a44`
- Base commit: `d7d2e5d6ff2c0d478f37af44da8b793696ef3e52`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

PR #513 (#506) added `chough checkpoint --move-gate`, refused `--drives` without `--holds` away from its stage (`refused:gate-holds-unstated`), and added the `Stage lag:` warning in `chough next` (and `docs/cli.md`), while deferring the workflow skill reference update to #512 because updating `skills/chough-workflow/references/checkpoint.md` also requires recording its released digest in `src/skill.rs` (`KNOWN_PREVIOUS`) and updating `tests/fixtures/skill-releases/manifest.json` and `MANIFEST_SHA256` in `tests/skill_releases.rs`.

## From the change's design.md

# Design

No architectural or data-format changes; updates only the workflow skill markdown reference, its released-digest entry in `src/skill.rs`, and the corresponding release-corpus manifest hash.

## From the change's testing.md

# Testing

Run:
- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test skill_releases --test cli --test checkpoint`

## Where these lessons go

- `specs/cli/cli.3md`
