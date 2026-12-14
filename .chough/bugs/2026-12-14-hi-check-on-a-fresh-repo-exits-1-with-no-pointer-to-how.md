---
kind: bug
id: 2026-12-14-hi-check-on-a-fresh-repo-exits-1-with-no-pointer-to-how
aliases: []
title: hi check on a fresh repo exits 1 with no pointer to how capture works
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: hi 0.8.0 via chough init, macOS, throwaway scratch repo, 2026-12-14
revision: 2a65a99a43fbd33cde996e80dd13baace5b8cd45
found_by: unknown agent (hc t1t7) (manual report)
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T01:08:38Z
updated: 2026-12-14T01:08:38Z
---
# hi check on a fresh repo exits 1 with no pointer to how capture works

**What happened:** A brand-new repo after chough init has 0 criteria; hi check prints '0 criteria - 0 families - 0 files' and exits 1; the one-line capture syntax (hi <ID> "sentence") is only discoverable in the hi --help prose under 'Capture is the default action'

Actual: Exit 1, no hint that hi <ID> "sentence" is the capture action

**Steps:** Trigger: fresh repo; chough init; hi check

**Expected:** hi check on an empty repo prints the capture one-liner as the next step (and ideally exits 0 for a structurally valid empty repo)

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T01:08:38Z · Reported (manual report) · by unknown agent (hc t1t7)
