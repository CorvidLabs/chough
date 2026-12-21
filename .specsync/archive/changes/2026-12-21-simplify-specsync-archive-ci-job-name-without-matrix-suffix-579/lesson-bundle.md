# Lesson bundle: simplify-specsync-archive-ci-job-name-without-matrix-suffix-579

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Simplify SpecSync Archive CI job name without matrix suffix (#579)
- **Kind**: Operations
- **Specs**: cli
- **Paths**: .github/workflows/ci.yml, tests/package.rs, docs/ci.md
- **Acceptance**: CI job is named SpecSync Archive without matrix suffix and package/docs tests pass

## Evidence

- Verification commit: `5a944c1663bd8b50491db4240734cf58248aae06`
- Base commit: `f4c56cf47edd3c883e44369e405e5f8709d49e39`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

PR #579 simplifies the `SpecSync Archive` CI job name by removing the redundant single-item `strategy.matrix.shard: [1]` matrix so GitHub Actions reports `SpecSync Archive` instead of `SpecSync Archive (1/1)` or `SpecSync Archive (1)`.

## From the change's testing.md

# Testing

Verified locally with `cargo test --locked --test package --test docs` (38/38 `package`, 23/23 `docs`).

## Where these lessons go

- `specs/cli/cli.3md`
