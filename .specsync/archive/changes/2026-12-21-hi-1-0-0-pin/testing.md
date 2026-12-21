---
change: hi-1-0-0-pin
artifact: testing
---

# Testing

- tests/package.rs's pin agreement test (TC-cli-0110) with 1.0.0 everywhere.
- The full `fledge lanes run verify` with hi 1.0.0 first on PATH (its toolchain step
  checks the installed hi against the CI pin), then hosted CI, which installs 1.0.0.
