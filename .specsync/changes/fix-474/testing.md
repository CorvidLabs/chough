---
change: fix-474
artifact: testing
---

# Testing

- Integration test in `tests/sessions.rs` with seven unfinished open sessions and no pointer.
- Case `.chough/cases/cli.several-open-sessions-hint.cases.toml` bound to `REQ-cli-037`.
- Full `fledge run test` and `fledge run lint`.
