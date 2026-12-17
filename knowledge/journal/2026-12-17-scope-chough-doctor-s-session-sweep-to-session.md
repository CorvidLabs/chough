---
id: 2026-12-17-scope-chough-doctor-s-session-sweep-to-session
title: Scope chough doctor's session sweep to --session
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T01:22:23Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-doctor-fix-session-scope.md
  - .specsync/archive/changes/2026-12-17-scope-doctor-session-sweep-to-the-named-session/
record: .chough/archive/sessions/2026-12-17-doctor-fix-session-scope.md
actor:
  - agent: claude-code
    terminal: trlcg
---
# Scope chough doctor's session sweep to --session

doctor --session now accepts an archived story and scopes the finished_session and unfinished_archive findings and fixes to that session; other findings stay repository-wide; an unknown name refuses as refused:session-not-found (REQ-cli-080). Verified: red-first test, doctor 38/38, case TC-cli-doctor-fix-session-scope passed.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-doctor-fix-session-scope.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-scope-doctor-session-sweep-to-the-named-session/)
