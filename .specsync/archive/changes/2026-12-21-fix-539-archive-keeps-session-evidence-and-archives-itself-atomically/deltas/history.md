---
spec: history
---

# Delta: history

## Modified

### REQUIREMENT REQ-history-017

Session archives keep every record. When a session directory holds any regular file besides `session.md`, archiving SHALL keep the flat story form of REQ-history-002 — the story is written to `.chough/archive/sessions/<id>.md`, and every evidence entry the story's receipts hold is ingested and its file removed before anything moves (REQ-records-013) — and SHALL then move the rest of the directory whole to `.chough/archive/sessions/<id>/`, keeping every remaining file byte-for-byte at its path under the folder: `evidence/<name>` stays `evidence/<name>`, and a screenshot stays beside the entry it belongs to under the moved folder, never moved beside the story. For a directory-form archive this clause supersedes REQ-history-002's "move its screenshots beside the story" and REQ-records-013's flat-screenshot placement: beside-the-story placement applies only to the flattened `session.md`-only form. The keep rules of #488 (REQ-history-012) apply within the moved folder: unheld entries and files not safe to remove are kept; nothing is dropped. Only a session directory holding nothing but `session.md` is flattened to the story alone, as today. The archiving step SHALL record itself: chough creates its own single commit containing exactly the move, or, when committing is not possible, writes a pending-marker under `.chough/archive/` naming the move, so a later third-party auto-commit can only observe a completed, self-recorded move. Every refusal (unsupported archive shape) SHALL save nothing and name the blocking paths.

#### Acceptance Criteria

- A session directory containing `session.md` plus an `evidence/` subdirectory archives to the flat story `.chough/archive/sessions/<id>.md` (held entries ingested into its Receipts and removed) plus `.chough/archive/sessions/<id>/evidence/...` holding every kept file byte-for-byte at its original relative path; screenshots remain beside their entries under `evidence/`, not beside the story.
- Unheld evidence files are kept inside the archived folder per the #488 rules and reported, never dropped.
- A session directory holding only `session.md` still archives to the flat `.chough/archive/sessions/<id>.md` form with screenshots beside the story, as today.
- The archiving step creates its own commit containing exactly the move, or writes a pending-marker when committing is not possible; a subsequent unrelated auto-commit records no chough-record deletions.
- Refusals save nothing and name the blocking paths.
