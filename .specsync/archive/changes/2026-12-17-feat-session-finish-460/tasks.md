---
change: feat-session-finish-460
artifact: tasks
---

# Tasks

- [x] Open Chough session and native `--no-spec-change` change `feat-session-finish-460`.
- [x] Cherry-pick `ab01d289` and `44cd99b0` cleanly, preserving `#494` behavior in `src/sessions.rs`.
- [x] Add `changelog.d/2026-12-17-feat-session-finish-460.md`.
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests (`sessions`, `next`, `stages`, `doctor`, `docs`).

Post-verification steps (plain text):
- Run `chough change check feat-session-finish-460`, `specsync change review feat-session-finish-460 --reviewer antigravity-agent --verdict pass`, and `chough change ship feat-session-finish-460`.
- Remove archived session folder via `chough doctor --fix --session 2026-12-17-feat-session-finish-460` and verify `chough doctor` exits 0.
- Push `feat/session-finish-460` and open PR referencing `Fixes #460`.
