---
id: 2026-12-22-ci-refuses-a-pull-request-that-still-carries-an-unfinished
title: CI refuses a pull request that still carries an unfinished Chough…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-22
time: 2026-12-22T21:18:58Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-22-no-open-chough-sessions.md
  - .specsync/archive/changes/2026-12-22-no-open-chough-sessions/
record: .chough/archive/sessions/2026-12-22-no-open-chough-sessions.md
actor:
  - agent: claude-code
    terminal: t2hr
---
# CI refuses a pull request that still carries an unfinished Chough…

CI refuses a pull request that still carries an unfinished Chough session

Why: 0xLeif decided "Approve the scope of no-open-chough-sessions": "yes and yes" (Claude Code session 2026-12-22, answering: do you agree with that sentence, and want me to build the check in both repos and open PRs for your review?); recorded by claude-code; a relayed claim, not authenticated; native approval driven by the gate close as 0xLeif (relayed: human words quoted above, recorded by claude-code; a relayed claim, not authenticated)

Verified: test-chough-sessions.sh passed; the script failed on main before #587, naming all 8 sessions; 67 docs, package and spec-split tests passed

Read more: [the story](../../.chough/archive/sessions/2026-12-22-no-open-chough-sessions.md) · [the archived change](../../.specsync/archive/changes/2026-12-22-no-open-chough-sessions/)
