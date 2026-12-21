# Lesson bundle: update-specsync-6-4-4-install-hint-assertions-in-tests

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Update specsync 6.4.4 install hint assertions in tests
- **Kind**: Operations
- **Paths**: tests/change.rs, tests/ready.rs
- **Acceptance**: cargo test --test change --test ready passes with specsync@6.4.4 install hint assertions

## Evidence

- Verification commit: `8c9b0bcd6e28dc7b234ee99399468ba421a50900`
- Base commit: `187c542c0fcbc9657921e4a29e4d7fec7e72f1b0`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

## Problem

PR #559 pinned SpecSync from `6.4.0` to `6.4.4` across CI, docs, `src/change.rs`, and `src/ready.rs`, leaving four integration test assertions in `tests/change.rs` and `tests/ready.rs` still expecting `specsync@6.4.0`.

## Goal

Update those four install-hint assertions to `specsync@6.4.4` so `tests/change.rs` and `tests/ready.rs` pass in CI.

## Non-goals

- Changing production behavior or requirement text (`--no-spec-change`).

## From the change's testing.md

# Testing

## Verification plan

- `cargo test --offline --test change --test ready --test package --test docs --test skill_releases` (172/172 passed).
- `specsync check --spec cli`.

## Acceptance checks

- `tests/change.rs` (`a_missing_specsync_refuses_naming_install_and_the_step_to_rerun`) passes.
- `tests/ready.rs` (`a_missing_specsync_names_the_install_command`, `a_specsync_without_the_dry_run_names_the_install_command`) passes.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
