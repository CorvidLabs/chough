---
change: fix-510-test-isolation
artifact: context
---

# Context

`Fixture::run` (via `Fixture::run_with_env` in `tests/common/mod.rs`) already sets `XDG_CONFIG_HOME` to `fixture.root().join(common::USER_CONFIG)` so integration tests never read the developer's `~/.config/chough/identity.toml` (REQ-records-008). However, the separate `run_env` helper in `tests/change.rs` and the `run_env` and `measure` helpers in `tests/timing.rs` did not set `XDG_CONFIG_HOME`, passing through the host environment. Additionally, `approve_resolves_the_actor_like_a_gate_close_does` in `tests/change.rs` passed `--actor Kyn` instead of a synthetic unconfigured actor name, causing failures on developer machines where that actor is configured (CorvidLabs/chough#510).
