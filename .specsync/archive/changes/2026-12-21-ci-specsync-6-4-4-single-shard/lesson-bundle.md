# Lesson bundle: ci-specsync-6-4-4-single-shard

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Ci-specsync-6-4-4-single-shard
- **Kind**: Operations
- **Specs**: cli
- **Paths**: .github/scripts/check-specsync-archive.py, .github/scripts/test-specsync-archive.py, .github/workflows/ci.yml, .specsync/config.toml, AGENTS.md, README.md, docs/ci.md, docs/cli.md, docs/exercises/feature-bug-loop.md, docs/integrations.md, docs/walkthrough.md, src/change.rs, src/ready.rs, tests/package.rs
- **Acceptance**: All SpecSync pins updated to 6.4.4, SpecSync Archive collapsed to 1 shard, tests/package.rs and tests/docs.rs pass

## Evidence

- Verification commit: `de65879e49af4201d8b5889fbdb28bd94d7e1df2`
- Base commit: `55f866ebe21045a7d3b43c8d2c860e9259ec044c`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Update Chough's SpecSync version pin from `6.4.0` to `6.4.4` (which carries v6.4.3's ~7x `check --strict --force` speedup and all 12 prebuilt GitHub release tarballs) and collapse `SpecSync Archive` from 4 shards to 1 shard.

## From the change's design.md

# Design

CI workflow and version-pin update only; no visual or architectural changes.

## From the change's testing.md

# Testing

- `cargo test --offline --test package -- versions_agree every_specsync_pin` (2/2 passed)
- `cargo test --offline --test docs` (23/23 passed)
- `cargo test --offline --test skill_releases` (8/8 passed)

## Where these lessons go

- `specs/cli/cli.3md`
