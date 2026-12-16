---
id: 2026-12-16-inbox-fold-keeps-from-attribution-and-skips-unrecorded
title: Inbox fold keeps from-attribution and skips unrecorded observations
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-16
time: 2026-12-16T15:09:22Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-16-fix-inbox-fold-attribution.md
  - .specsync/archive/changes/2026-12-16-inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids/
record: .chough/archive/sessions/2026-12-16-fix-inbox-fold-attribution.md
actor:
  - terminal: t1x6
---
# Inbox fold keeps from-attribution and skips unrecorded observations

Fixed REQ-history-009 (bug 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history): chough inbox fold now stores from <from>: <text> for decision, completed, and question entries, and skips observation entries with no backing evidence record (leaving them unfolded, warning on stderr, and listing them in JSON skipped). Verified: tests/sessions.rs 54/54, checkpoint 5/5, output_safety 8/8, records 19/19, workflow_authority 8/8, clippy clean, both new cases passing.

Read more: [the story](../../.chough/archive/sessions/2026-12-16-fix-inbox-fold-attribution.md) · [the archived change](../../.specsync/archive/changes/2026-12-16-inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids/)
