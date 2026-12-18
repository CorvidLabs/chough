---
change: fix-508-withdrawn-gate
artifact: tasks
---

# Tasks

- [x] Set `withdrawn` on every `gate-closed` entry queued by `chough checkpoint --clear-awaiting-human` in `src/checkpoint.rs`.
- [x] Strip the ` (withdrawn)` display suffix on read in `src/session_md.rs` when `withdrawn` is set so round-trip parsing and timing gate pairing remain accurate.
- [x] Add regression test in `tests/checkpoint.rs` and update `tests/cli.rs`.
- [x] Add `changelog.d/2026-12-18-fix-508-withdrawn-gate.md`.
- [x] Run formatting, clippy, unit tests, and integration tests.
