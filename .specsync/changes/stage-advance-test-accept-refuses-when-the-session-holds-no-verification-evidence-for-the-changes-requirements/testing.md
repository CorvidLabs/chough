---
change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
artifact: testing
---

# Testing

- Unit/integration pins in tests/stages.rs (red first) per the plan's step 1.
- Full suite: cargo test --locked (all binaries).
- Environments: local-macos-arm64; CI linux lane on push.
