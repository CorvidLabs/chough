# Lesson bundle: fix-397

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 397
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/evidence.rs, tests/cli.rs, docs/cli.md, specs/cli/requirements.md, changelog.d/2026-12-16-fix-397.md, .chough/cases/cli.evidence-underscore-module.cases.toml
- **Acceptance**: chough evidence add --requirement REQ-<module>-<n> records when the module's spec folder spells a hyphen of the ID as an underscore (specs/hash_cache/ for REQ-hash-cache-006); an exact folder name still wins, and an ID no folder resolves is still refused.

## Evidence

- Verification commit: `81c0abd09631722e9fbae838ffcbd2e5b465f139`
- Base commit: `091fe723c20c14911e7a9cb285024a4586b6f174`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Issue #397, found while dogfooding Chough on spec-sync: `chough evidence add --requirement REQ-hash-cache-006` looks for `specs/hash-cache/requirements.md`, but SpecSync spells that module's folder `specs/hash_cache/` and writes a hyphen in its requirement IDs, so no requirement of an underscored module can be linked. The same derivation in `owning_module` means the "belongs to module" hint never names such a module either.

## From the change's design.md

# Design

In `src/evidence.rs`, add `requirement_module(root, id)`: take `<module>` from `REQ-<module>-<n>`; when `specs/<module>/` is a folder, use it; otherwise list the folders directly under `specs/` and use the one folder whose name, with each `_` read as `-`, equals `<module>`. None or more than one keeps the ID's own spelling, so the refusal is unchanged. `validate_evidence_links` (no `--contract`) and `owning_module` use it, so the companion searched, the delta consulted (`deltas/<folder>.md`) and the module named in a refusal are the real folder.

## From the change's testing.md

# Testing

- Integration test in `tests/cli.rs`: a project with `specs/hash_cache/` holding `REQ-hash-cache-1`; `chough evidence add --criterion <id> --requirement REQ-hash-cache-1` records; with `--contract` naming another module it is refused naming module `hash_cache`.
- Case definition `.chough/cases/cli.evidence-underscore-module.cases.toml` bound to `REQ-cli-005`.
- Full `fledge run test` and `fledge run lint`.

## Where these lessons go

- `specs/cli/cli.3md`
