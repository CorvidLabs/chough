---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: tasks
---

# Tasks

- [x] Read .chough archive/session code paths (doctor --fix archiving, session new archiving) and map where deletion happens today.
- [x] Implement carry-or-refuse archiving (REQ-cli-089 AC1/AC2: whole-directory move, flat form only for session.md-only).
- [x] Implement self-recording archive step (own commit or pending-marker; AC3).
- [x] doctor --fix per-path listing before moving/deleting (AC4).
- [x] chough next pending-archive routing (AC5).
- [x] doctor --leaks archive-integrity check (AC6).
- [x] Red-first tests in tests/doctor.rs and tests/sessions.rs bound in the cases file.
- [x] Full green: cargo test --locked, fmt, clippy; chough cases check; change check --commit; ready exit 0.
