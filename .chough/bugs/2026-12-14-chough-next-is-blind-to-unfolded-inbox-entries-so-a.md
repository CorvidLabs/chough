---
kind: bug
id: 2026-12-14-chough-next-is-blind-to-unfolded-inbox-entries-so-a
aliases: []
title: chough next is blind to unfolded inbox entries, so a coordinator never learns a second agent reported back
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: chough 0.6.5, fresh-init scratch repo, gemini-4-neon-medium, 2026-12-14
revision: 61d6df190e82135889ce18c9bdbc8b4d2702b0c1
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T04:24:48Z
updated: 2026-12-14T04:24:48Z
---
# chough next is blind to unfolded inbox entries, so a coordinator never learns a second agent reported back

**What happened:** Stranger-lens dogfood run B (gemini-4-neon, 2026-12-14): with 3 unfolded inbox entries from agent-2 (including a completed item and a question), chough next printed Open questions: none and made zero mention of the inbox, inbox list or inbox fold

Actual: No mention; the coordinator discovers the report only by manually running inbox list

**Steps:** Trigger: agent-2 adds inbox entries; agent-1 runs chough next

**Expected:** next surfaces unread inbox entries (count + senders) as part of the cycle's next action

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T04:24:48Z · Reported (manual report) · by unknown agent (hc t1t7)
