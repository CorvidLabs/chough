---
change: update-specsync-6-4-4-install-hint-assertions-in-tests
artifact: context
---

# Context

## Problem

PR #559 pinned SpecSync from `6.4.0` to `6.4.4` across CI, docs, `src/change.rs`, and `src/ready.rs`, leaving four integration test assertions in `tests/change.rs` and `tests/ready.rs` still expecting `specsync@6.4.0`.

## Goal

Update those four install-hint assertions to `specsync@6.4.4` so `tests/change.rs` and `tests/ready.rs` pass in CI.

## Non-goals

- Changing production behavior or requirement text (`--no-spec-change`).
