---
change: scope-doctor-session-sweep-to-the-named-session
artifact: design
---

# Design

- `src/main.rs`: `chough doctor` is left out of the generic open-session pin. Its
  requested name resolves through `sessions::resolve_any` (open session or archived
  story), the ID taken from the file it returns; an open one is still pinned (REQ-cli-037); the resolved ID goes to
  `DoctorArgs::scope` (a skipped clap field). An unknown name is refused before doctor runs.
- `src/doctor.rs`: `session_findings` keeps only the scope's `finished_session` and
  `unfinished_archive` findings when `scope` is set. Nothing else changes.
