---
id: 2026-12-16-session-new-warns-on-stderr-and-reports-previous-on-pointer
title: Session new warns on stderr and reports previous on pointer flip
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-16
time: 2026-12-16T15:41:01Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-16-fix-session-new-pointer-warning.md
  - .specsync/archive/changes/2026-12-16-session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer/
record: .chough/archive/sessions/2026-12-16-fix-session-new-pointer-warning.md
actor:
  - terminal: t1x6
---
# Session new warns on stderr and reports previous on pointer flip

Fixed REQ-history-006 (bug 2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared): chough session new now warns on stderr naming the previous and new session IDs and --session/CHOUGH_SESSION, and includes previous in JSON output when another open session was already active. Verified: tests/sessions.rs 53/53, tests/session_pin.rs 7/7, clippy clean, TC-history-session-new-pointer-warning passed.

Read more: [the story](../../.chough/archive/sessions/2026-12-16-fix-session-new-pointer-warning.md) · [the archived change](../../.specsync/archive/changes/2026-12-16-session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer/)
