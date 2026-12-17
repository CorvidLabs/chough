---
change: fix-close-hygiene
artifact: design
---

# Design

No canonical spec or schema changes are required:

- `src/library.rs`: Include `chough library index` in the deferred `librarian_index` hint when archiving defers index rebuilding (`#490`).
- `src/session_md.rs` and `src/sessions.rs`: Mark withdrawn gates in the archived session story when `chough session close` runs.
- `src/sessions.rs`: Include the recorded `native_change` identifier in the `chough session close` report (`#489`).
- `changelog.d/2026-12-17-fix-close-hygiene.md`: Add a bullet-only changelog fragment covering all three fixes.
