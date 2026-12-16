---
kind: bug
id: 2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history
aliases: []
title: inbox fold strips from-attribution from session.md and history, and silently promotes unrecorded observation ids into the checkpoint
status: verified
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence:
  - 2026-12-16-fix-inbox-fold-attribution/2026-12-16-inbox-fold-red-first-repro
  - 2026-12-16-fix-inbox-fold-attribution/2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2
  - 2026-12-16-fix-inbox-fold-attribution/2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141
receipts: []
environment: chough 0.6.5, fresh-init scratch repo, gemini-4-neon-medium, 2026-12-14
revision: 61d6df190e82135889ce18c9bdbc8b4d2702b0c1
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T04:24:48Z
updated: 2026-12-16T15:10:03Z
---
# inbox fold strips from-attribution from session.md and history, and silently promotes unrecorded observation ids into the checkpoint

**What happened:** Stranger-lens dogfood run B (gemini-4-neon, 2026-12-14): before folding, chough inbox list preserved from: agent-2; after chough inbox fold, session.md's Where-it-stands, Open-threads and What-was-verified sections record the same items with no author, the timeline/history record nothing for the fold, and an observation id with no backing record (recorded: false, warned at add time) was silently promoted into the checkpoint's observations list — the second agent's attribution survives only in unlinked files under agent/inbox/folded/

Actual: Attribution lost at fold; unrecorded id promoted silently

**Steps:** Trigger: two agents in one repo: agent-2 reports via chough inbox add --from agent-2; agent-1 runs chough inbox fold

**Expected:** Folded records keep the from-attribution in session.md and history, and an unrecorded observation id never enters the checkpoint's observations (or the fold refuses/warns past the add-time warning)

**Why it matters:** Not yet assessed.

**Fix:** Updated InboxCommand::Fold in src/sessions.rs to store from <from>: <text> for decision/completed/question entries and skip unrecorded observation IDs (warning on stderr and reporting skipped in JSON). Verified by TC-history-inbox-fold-preserves-from-attribution and TC-history-inbox-fold-skips-unrecorded-observation.

## Log

- 2026-12-14T04:24:48Z · Reported (manual report) · by unknown agent (hc t1t7)
- 2026-12-16T15:06:33Z · status: open -> verified; evidence: [2026-12-16-inbox-fold-red-first-repro](../sessions/2026-12-16-fix-inbox-fold-attribution/evidence/2026-12-16-inbox-fold-red-first-repro.md), [2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2](../sessions/2026-12-16-fix-inbox-fold-attribution/evidence/2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2.md), [2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141](../sessions/2026-12-16-fix-inbox-fold-attribution/evidence/2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141.md); fix: Updated InboxCommand::Fold in src/sessions.rs to store from <from>: <text> for decision/completed/question entries and skip unrecorded observation IDs (warning on stderr and reporting skipped in JSON). Verified by TC-history-inbox-fold-preserves-from-attribution and TC-history-inbox-fold-skips-unrecorded-observation. · by unknown agent (hc t1x6)
- 2026-12-16T15:10:03Z · Evidence now in its archived session: [2026-12-16-inbox-fold-red-first-repro](../archive/sessions/2026-12-16-fix-inbox-fold-attribution.md), [2026-12-16-tc-history-inbox-fold-preserves-from-attribution-c4a6d2](../archive/sessions/2026-12-16-fix-inbox-fold-attribution.md), [2026-12-16-tc-history-inbox-fold-skips-unrecorded-observation-258141](../archive/sessions/2026-12-16-fix-inbox-fold-attribution.md) · by unknown agent (hc t1x6)
