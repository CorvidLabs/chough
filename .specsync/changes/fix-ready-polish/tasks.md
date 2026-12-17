---
change: fix-ready-polish
artifact: tasks
---

# Tasks

- [x] Cherry-pick `36757646` (#483), `5ccf9b07` (#484), and `2b038b3d` (#486).
- [x] Add `changelog.d/2026-12-17-fix-ready-polish.md`.
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests.

Post-verification steps (plain text):
- Run `chough change check fix-ready-polish`, `specsync change review fix-ready-polish --reviewer antigravity-agent --verdict pass`, and `chough change ship fix-ready-polish`.
- Remove archived session folder via `chough doctor --fix --session 2026-12-17-fix-ready-polish` and confirm `chough doctor` exits 0.
- Push branch and open PR on `CorvidLabs/chough`.
