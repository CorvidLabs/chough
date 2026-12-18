---
change: fix-506
artifact: research
---

# Research

- `Drives::default_for` (src/humans.rs) maps plan to approve, accept to review, else
  none; `checkpoint --awaiting-human` defaults `holds` to the current stage.
- `chough timing` pairs `gate-opened`/`gate-closed` by text; a second `gate-opened` for
  an open gate is read as a close with no record, so re-opening cannot model a move.
- Alternatives rejected: advancing the stage automatically from `change approve/check`
  (skips the stage's checks and gates); matching the gate text for "review" (fragile).
