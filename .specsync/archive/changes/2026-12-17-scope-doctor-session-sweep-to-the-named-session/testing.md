---
change: scope-doctor-session-sweep-to-the-named-session
artifact: testing
---

# Testing

- New integration tests in `tests/doctor.rs`: `doctor_fix_with_session_finishes_only_that_archive` and `doctor_refuses_a_session_name_it_cannot_resolve`.
- Existing doctor tests unchanged (no `--session`: full sweep).
- Case `TC-cli-doctor-fix-session-scope` bound to REQ-cli-080 and DRIVE-17.
