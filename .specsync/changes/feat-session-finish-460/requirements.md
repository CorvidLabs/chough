---
change: feat-session-finish-460
artifact: requirements
---

# Requirements

- Provide `chough session finish` to archive a stranded session.
- Record the stages the stranded session never walked when archiving it.
- Withdraw the stranded session's open gates consistently with `chough session close`.
- Preserve `#494`'s `native_change_note` and withdrawn-gate marking in `src/sessions.rs`.
- Update `README.md`, `docs/cli.md`, tests, and `changelog.d/2026-12-17-feat-session-finish-460.md`.
