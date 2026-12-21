---
change: update-specsync-6-4-4-install-hint-assertions-in-tests
artifact: plan
---

# Plan

## Approach

Update the four `cargo install --locked specsync@6.4.0` assertions in `tests/change.rs` and `tests/ready.rs` to `specsync@6.4.4`.

## Out of scope

- Any production source or spec changes.

## Steps

1. Update `tests/change.rs:699` to assert `specsync@6.4.4`.
2. Update `tests/ready.rs:570`, `579`, and `1008` to assert `specsync@6.4.4`.
3. Run `cargo test --offline --test change --test ready --test package --test docs --test skill_releases`.

## Risks

- None; test-only pin alignment.

## Constraints consulted

- FLOW-18: keep install hints and tests in agreement with the pinned SpecSync version.
