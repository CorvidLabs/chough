# Lesson bundle: fix-510-test-isolation

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-510-test-isolation
- **Kind**: Feature
- **Paths**: tests/change.rs, tests/timing.rs, changelog.d/2026-12-18-fix-510-test-isolation.md
- **Acceptance**: tests/change.rs and tests/timing.rs isolate XDG_CONFIG_HOME to fixture.root().join(common::USER_CONFIG), unconfigured-actor test uses SYNTHETIC-unconfigured, and cargo fmt/clippy/test pass

## Evidence

- Verification commit: `9b2aca218c5aa5d4259886bb79f49f8985cb4aab`
- Base commit: `ec22503441e242bb6118c567fb3f561e8aff0ce0`
- Verified by: `specsync check --spec cli --spec reporting`

## From the change's context.md

# Context

`Fixture::run` (via `Fixture::run_with_env` in `tests/common/mod.rs`) already sets `XDG_CONFIG_HOME` to `fixture.root().join(common::USER_CONFIG)` so integration tests never read the developer's `~/.config/chough/identity.toml` (REQ-records-008). However, the separate `run_env` helper in `tests/change.rs` and the `run_env` and `measure` helpers in `tests/timing.rs` did not set `XDG_CONFIG_HOME`, passing through the host environment. Additionally, `approve_resolves_the_actor_like_a_gate_close_does` in `tests/change.rs` passed `--actor Kyn` instead of a synthetic unconfigured actor name, causing failures on developer machines where that actor is configured (CorvidLabs/chough#510).

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test change --test timing`

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
