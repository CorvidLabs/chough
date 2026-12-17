---
id: fix-488
state: verifying
type: bug_fix
base_commit: 651a6792c21af334440d339e3080608fcd542cbd
---

# Fix 488

## Intent

fix 488

## Affected Canonical Specs

- `history`
- `cli`

## Acceptance Criteria

- session close and archive ingest all valid top-level evidence/*.md records (including those unreferenced in session.md) into ## Receipts and What was verified, move .png/.jpg/.jpeg screenshots beside the story, and preserve + report any unheld files under evidence/ (non-.md non-screenshot files, nested files, or unheld entries) instead of silently deleting them

## No-spec Rationale

REQ-history-006 and REQ-history-012 already require archiving and doctor to never silently drop unheld evidence files and to report every kept file
