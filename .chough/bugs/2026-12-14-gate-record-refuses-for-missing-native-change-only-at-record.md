---
kind: bug
id: 2026-12-14-gate-record-refuses-for-missing-native-change-only-at-record
aliases: []
title: gate record refuses for missing native change only at record time, after the full record command is built
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: chough 0.6.5, macOS, throwaway scratch repo, 2026-12-14
revision: 2a65a99a43fbd33cde996e80dd13baace5b8cd45
found_by: unknown agent (hc t1t7) (manual report)
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T01:08:42Z
updated: 2026-12-14T01:08:42Z
---
# gate record refuses for missing native change only at record time, after the full record command is built

**What happened:** chough checkpoint --awaiting-human accepts the gate text; the refusal 'Run chough checkpoint --native-change <id> first' surfaces only at chough gate record time, after the agent has already composed and attempted the full record (digest + --words + --where)

Actual: Refusal arrives one step later, costing a wasted record attempt

**Steps:** Trigger: fresh repo; open a gate with checkpoint --awaiting-human before any native change is recorded; chough gate record ...

**Expected:** The missing-native-change precondition is reported at checkpoint --awaiting-human time (or the gate list line names it)

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T01:08:42Z · Reported (manual report) · by unknown agent (hc t1t7)
