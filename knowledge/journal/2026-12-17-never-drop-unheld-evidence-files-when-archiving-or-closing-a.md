---
id: 2026-12-17-never-drop-unheld-evidence-files-when-archiving-or-closing-a
title: Never drop unheld evidence files when archiving or closing a session
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T04:46:19Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-488.md
  - .specsync/archive/changes/2026-12-17-fix-488/
record: .chough/archive/sessions/2026-12-17-fix-488.md
actor:
  - terminal: t1x6
---
# Never drop unheld evidence files when archiving or closing a session

Never drop unheld evidence files when archiving or closing a session (REQ-history-006, REQ-history-012, #488)

Verified: Ran cargo test --locked --test sessions -- --exact session_close_preserves_unheld_evidence_and_ingests_unreferenced_entries for TC-history-session-close-preserves-unheld-evidence: passed (exit 0). - 800728c9a0b7; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-488.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-488/)
