---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: testing
---

# Testing

Canonical lane: `cargo test --locked` (repo testing spec pins unit + integration targets).

| Case | Target | Evidence |
|------|--------|----------|
| TC-cli-archive-keeps-evidence | tests/sessions.rs | pending |
| TC-cli-archive-self-recording | tests/sessions.rs | pending |
| TC-cli-doctor-fix-lists-moves | tests/doctor.rs | pending |
| TC-cli-next-pending-archive-review | tests/doctor.rs | pending |
| TC-cli-leaks-names-unreferenced | tests/doctor.rs | pending |

Red-first required for each bound case before implementation.
