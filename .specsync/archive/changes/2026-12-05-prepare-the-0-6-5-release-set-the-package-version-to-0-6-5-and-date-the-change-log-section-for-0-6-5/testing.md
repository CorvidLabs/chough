---
change: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
artifact: testing
---

# Testing

Structural checks (no product behavior change — version bump + record
assembly):

- `cargo test --locked` at 0.6.5 — all suites pass.
- `chough library index --check` — exit 0, index current.
- `fledge run release-check` — exit 0.