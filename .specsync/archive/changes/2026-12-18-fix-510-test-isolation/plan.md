---
change: fix-510-test-isolation
artifact: plan
---

# Plan

## Approach

Cherry-pick commit `991b5ca2` from `autoresearch/agent-friction-2026-12-17` onto `fix/test-isolation-510`, verify `tests/common/mod.rs` already isolates `XDG_CONFIG_HOME`, and add a changelog fragment in `changelog.d/2026-12-18-fix-510-test-isolation.md`.

## Out of scope

No production source code or canonical specification changes.

## Steps

1. Verify `Fixture::run` / `Fixture::run_with_env` in `tests/common/mod.rs` already sets `XDG_CONFIG_HOME` to `fixture.root().join(USER_CONFIG)`.
2. Cherry-pick `991b5ca2` to update `tests/change.rs` and `tests/timing.rs`.
3. Add `changelog.d/2026-12-18-fix-510-test-isolation.md`.
4. Run formatting, clippy, and targeted integration tests.

## Risks

None; explicit `env` pairs passed by individual tests still override the default `XDG_CONFIG_HOME` because `XDG_CONFIG_HOME` is set before applying per-test `env` overrides.

## Constraints consulted

Honors `REQ-records-008` test isolation and synthetic actor naming conventions.
