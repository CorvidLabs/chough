---
id: 2026-12-17-bound-the-relayed-approvals-doctor-list
title: Bound the relayed_approvals doctor list
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T01:20:14Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-doctor-relayed-bound.md
  - .specsync/archive/changes/2026-12-17-bound-the-relayed-approvals-doctor-finding/
record: .chough/archive/sessions/2026-12-17-doctor-relayed-bound.md
actor:
  - agent: claude-code
    terminal: trlcg
---
# Bound the relayed_approvals doctor list

chough doctor's relayed_approvals finding keeps the exact count but lists at most 10 approvals, open sessions first, archived newest first, with omitted when cut; doctor output on a branch fell from 72,876 to 3,710 bytes. Verified: new red-first test, doctor 37/37, case TC-cli-doctor-relayed-bound passed.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-doctor-relayed-bound.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-bound-the-relayed-approvals-doctor-finding/)
