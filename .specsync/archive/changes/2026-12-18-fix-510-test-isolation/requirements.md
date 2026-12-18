---
change: fix-510-test-isolation
artifact: requirements
---

# Requirements

No canonical spec changes. Existing requirement `REQ-records-008` already specifies that tests do not read the host machine's identity file; this change aligns `tests/change.rs` and `tests/timing.rs` with `Fixture::run` in `tests/common/mod.rs` and uses a synthetic actor name (`SYNTHETIC-unconfigured`) in `approve_resolves_the_actor_like_a_gate_close_does`.
