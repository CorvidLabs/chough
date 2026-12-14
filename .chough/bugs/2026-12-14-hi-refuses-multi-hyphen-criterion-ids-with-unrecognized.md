---
kind: bug
id: 2026-12-14-hi-refuses-multi-hyphen-criterion-ids-with-unrecognized
aliases: []
title: hi refuses multi-hyphen criterion ids with 'unrecognized subcommand' and chough checkpoint --criterion accepts nonexistent ids with no way to remove them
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
# hi refuses multi-hyphen criterion ids with 'unrecognized subcommand' and chough checkpoint --criterion accepts nonexistent ids with no way to remove them

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14): hi HI-DF-1 '...' failed with error: unrecognized subcommand 'HI-DF-1' — the <FAMILY>-<N> single-hyphen id rule is never stated in the error; then chough checkpoint --criterion HI-DF-1 exited 0 (saved: true) referencing a criterion that does not exist, and checkpoint --help has no flag to remove a wrong criterion reference (only --remove-completed/--clear-blockers/--clear-awaiting-human), so session.md needed a hand edit

Actual: Opaque refusal then a silent false reference with no undo

**Steps:** Trigger: fresh init; hi HI-DF-1 "..."; chough checkpoint --criterion HI-DF-1

**Expected:** hi's error names the valid id shape (or HI-DF-1 is accepted as family HI-DF); checkpoint --criterion refuses ids absent from hi/ (or warns), and a remove flag exists

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:52:42Z · Reported (manual report) · by unknown agent (hc t1t7)
