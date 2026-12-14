---
kind: bug
id: 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history
aliases: []
title: inbox fold strips from-attribution from session.md and history, and silently promotes unrecorded observation ids into the checkpoint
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
# inbox fold strips from-attribution from session.md and history, and silently promotes unrecorded observation ids into the checkpoint

**What happened:** Stranger-lens dogfood run B (gemini-4-neon, 2026-12-14): before folding, chough inbox list preserved from: agent-2; after chough inbox fold, session.md's Where-it-stands, Open-threads and What-was-verified sections record the same items with no author, the timeline/history record nothing for the fold, and an observation id with no backing record (recorded: false, warned at add time) was silently promoted into the checkpoint's observations list — the second agent's attribution survives only in unlinked files under agent/inbox/folded/

Actual: Attribution lost at fold; unrecorded id promoted silently

**Steps:** Trigger: two agents in one repo: agent-2 reports via chough inbox add --from agent-2; agent-1 runs chough inbox fold

**Expected:** Folded records keep the from-attribution in session.md and history, and an unrecorded observation id never enters the checkpoint's observations (or the fold refuses/warns past the add-time warning)

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T04:24:48Z · Reported (manual report) · by unknown agent (hc t1t7)
