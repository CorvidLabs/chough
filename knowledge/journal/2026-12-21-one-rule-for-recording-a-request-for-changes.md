---
id: 2026-12-21-one-rule-for-recording-a-request-for-changes
title: One rule for recording a request for changes
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T21:11:01Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-fix-434.md
  - .specsync/archive/changes/2026-12-21-fix-434/
record: .chough/archive/sessions/2026-12-21-fix-434.md
actor:
  - agent: claude-code
    terminal: t2gc
---
# One rule for recording a request for changes

One rule for recording a request for changes: --verdict block at a review gate, --no-native only for a decision that is neither an approval nor a review; close #434

Why: 0xLeif decided "Implementation review of fix-434": "yes continue" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request naming #434 (one rule for recording a request for changes; list f98c474801d1, gate 1)); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-434 as 0xLeif with verdict pass

Verified: REQ-cli-050's #434 criterion (the --no-native help names --verdict block for a request for changes at a review gate) is the help text tests/humans.rs::the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review checks; that test passed in case run 2026-12-21-tc-records-request-for-changes-rule-1158b9 on this tree.

Read more: [the story](../../.chough/archive/sessions/2026-12-21-fix-434.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-fix-434/)
