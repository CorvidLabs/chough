---
change: coverage-for-the-fifteenth-delta-consequence-pin-in-tests-records-rs
artifact: testing
---

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-records-017 | Full pinned suite after the rebase onto main: 1198 passed / 0 failed (records target included — `small_key_screenshots_are_committed_beside_the_story` green with the reconciled evidence/ placement). Worker run before push: 1166/0/1; the delta from the rebase is main's merged arcs. |

## Environment

local; pinned 1.89.0 toolchain; `cargo test --locked --no-fail-fast`; no external services.
