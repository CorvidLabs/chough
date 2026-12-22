---
id: 2026-12-22-fix-chough-539-archiving-a-session-must-not-silently-drop
title: "Fix chough #539: archiving a session must not silently drop…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T20:52:10Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-20-fix-539.md
  - .specsync/archive/changes/2026-12-21-fix-539-archive-keeps-session-evidence-and-archives-itself-atomically/
record: .chough/archive/sessions/2026-12-20-fix-539.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# Fix chough #539: archiving a session must not silently drop…

Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

Why: 0xLeif decided "Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 1 (fix-539), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option…

Verified: fledge run fmt, fledge run lint (clippy -D warnings) and chough cases check all exit 0 on this tree; chough cases run passes 5/5 bound cases with observations recorded.

Read more: [the story](../../.chough/archive/sessions/2026-12-20-fix-539.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-fix-539-archive-keeps-session-evidence-and-archives-itself-atomically/)
