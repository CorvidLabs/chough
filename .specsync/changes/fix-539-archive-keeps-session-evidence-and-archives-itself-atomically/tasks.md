---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: tasks
---

# Tasks

- [ ] Read .chough archive/session code paths (doctor --fix archiving, session new archiving) and map where deletion happens today.
- [ ] Implement carry-or-refuse archiving (REQ-cli-089 AC1/AC2: whole-directory move, flat form only for session.md-only).
- [ ] Implement self-recording archive step (own commit or pending-marker; AC3).
- [ ] doctor --fix per-path listing before moving/deleting (AC4).
- [ ] chough next pending-archive routing (AC5).
- [ ] doctor --leaks archive-integrity check (AC6).
- [ ] Red-first tests in tests/doctor.rs and tests/sessions.rs bound in the cases file.
- [ ] Full green: cargo test --locked, fmt, clippy; chough cases check; change check --commit; ready exit 0.
