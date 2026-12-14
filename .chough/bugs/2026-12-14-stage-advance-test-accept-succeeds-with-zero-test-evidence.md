---
kind: bug
id: 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence
aliases: []
title: stage advance test->accept succeeds with zero test evidence right after next says evidence is required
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
revision: 2d87dcd7e3c8e744a06729e8100ed4c6473834bd
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T03:52:42Z
updated: 2026-12-14T03:52:42Z
---
# stage advance test->accept succeeds with zero test evidence right after next says evidence is required

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14): at stage test, chough next's Why said 'Recorded test evidence is needed before accept: run the affected cases or record a manual result with chough evidence add; native verification is not product proof' — but chough stage advance immediately exited 0 (test -> accept) with no evidence recorded, so the stated precondition is not enforced

Actual: Advance succeeds; the requirement is advisory in wording only

**Steps:** Trigger: fresh init; walk to stage test without running cases or adding evidence; chough stage advance

**Expected:** The accept advance enforces the evidence precondition next itself states (or next stops calling it required)

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:52:42Z · Reported (manual report) · by unknown agent (hc t1t7)
