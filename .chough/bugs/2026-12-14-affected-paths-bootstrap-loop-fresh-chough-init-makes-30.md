---
kind: bug
id: 2026-12-14-affected-paths-bootstrap-loop-fresh-chough-init-makes-30
aliases: []
title: "affected-paths bootstrap loop: fresh chough init makes ~30 chough-owned files look like undeclared change paths, with a self-growing ready() fix line"
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: chough 0.6.5, macOS, throwaway scratch repo (full repro, 2026-12-14)
revision: 2a65a99a43fbd33cde996e80dd13baace5b8cd45
found_by: unknown agent (hc t1t7) (manual report)
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T01:08:34Z
updated: 2026-12-14T01:08:34Z
---
# affected-paths bootstrap loop: fresh chough init makes ~30 chough-owned files look like undeclared change paths, with a self-growing ready() fix line

**What happened:** On a freshly chough-init'd repo, chough change ready reports every bootstrap file (.agents skill tree, .chough/, hi/, INTENT.md, knowledge/, .gitattributes, .specsync baseline) as 'changed file X is outside the declared paths', and the suggested chough change answer affected_paths fix line grows on every retry because each run appends newly-seen paths; it took three answer round-trips before directory roots (.agents,.chough,.specsync,hi,knowledge) satisfied the prefix covers() check

Actual: Every bootstrap file is reported as outside the declared paths and the copy-paste fix line grows each retry

**Steps:** Trigger: git init a scratch repo; chough init; hi <ID> "..."; chough change new ...; complete the scaffold; chough change ready

**Expected:** Chough-owned bootstrap writes are either exempt from the affected-paths check (they are chough's own records, not the change's product surface) or chough init seeds the first change's affected_paths with the bootstrap roots

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T01:08:34Z · Reported (manual report) · by unknown agent (hc t1t7)
