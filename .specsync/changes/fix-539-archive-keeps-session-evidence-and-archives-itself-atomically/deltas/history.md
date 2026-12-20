---
spec: history
---

# Delta: history

## Added

### REQUIREMENT REQ-history-017

Session archives keep every record. Archiving a session directory (by `chough doctor --fix` or any other chough archiving path) SHALL refuse to delete a session directory that holds any regular file besides `session.md`; it SHALL instead move the whole directory to `.chough/archive/sessions/<id>/` — keeping `session.md` and every subdirectory such as `evidence/` byte-for-byte — after printing one line per moved path. Only a session directory holding nothing but `session.md` MAY be flattened to `.chough/archive/sessions/<id>.md` as today. The archiving step SHALL record itself: chough creates its own single commit containing exactly the move, or, when committing is not possible, writes a pending-marker under `.chough/archive/` naming the move, so a later third-party auto-commit can only observe a completed, self-recorded move. Every refusal (unsupported archive shape) SHALL save nothing and name the blocking paths.

#### Acceptance Criteria

- A session directory containing `session.md` plus an `evidence/` subdirectory with tracked files archives to `.chough/archive/sessions/<id>/evidence/...` with every file present byte-for-byte, and nothing under `.chough/sessions/` is deleted.
- A session directory holding only `session.md` still archives to the flat `.chough/archive/sessions/<id>.md` form.
- The archiving step creates its own commit containing exactly the move, or writes a pending-marker when committing is not possible; a subsequent unrelated auto-commit records no chough-record deletions.
- Refusals save nothing and name the blocking paths.
