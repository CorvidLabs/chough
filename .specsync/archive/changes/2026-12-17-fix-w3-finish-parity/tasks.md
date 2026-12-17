---
change: fix-w3-finish-parity
artifact: tasks
---

# Tasks

- [x] Open Chough session and native `--no-spec-change` change `fix-w3-finish-parity`.
- [x] Cherry-pick `94b77451`, `a3ce8d81`, `53f07108`, `bbf8d7cd` cleanly in order.
- [x] Add `changelog.d/2026-12-17-fix-w3-finish-parity.md`.
- [x] Verify `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.

Post-verification steps (not checkboxes):
- Run `specsync change review fix-w3-finish-parity --reviewer antigravity-agent --verdict pass`.
- Run `chough change ship fix-w3-finish-parity`.
- Run `chough doctor --fix --session 2026-12-17-fix-w3-finish-parity` and verify `chough doctor` exits 0.
- Push `fix/wave3-session-finish-parity` and open PR referencing `Refs #460`.
