---
change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
artifact: testing
---

# Testing

- Integration test `session_new_warns_and_reports_previous_when_flipping_active_pointer` in `tests/sessions.rs`:
  1. First `chough session new alpha` emits no pointer-flip warning on stderr and omits `previous` in JSON.
  2. Second `chough session new beta` prints `chough: active session was <alpha>. It is now <beta>. Other shells in this checkout still follow the pointer unless they pass --session or set CHOUGH_SESSION.` on stderr and sets `previous` to `<alpha>` in JSON.
- Case definition `.chough/cases/cli.session-new-warning.cases.toml` bound to `REQ-cli-037` and `DRIVE-3`.
- Full `tests/sessions.rs` and `tests/session_pin.rs` plus `cargo clippy`.
