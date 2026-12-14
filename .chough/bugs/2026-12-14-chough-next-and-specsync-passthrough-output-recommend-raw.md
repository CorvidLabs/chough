---
kind: bug
id: 2026-12-14-chough-next-and-specsync-passthrough-output-recommend-raw
aliases: []
title: chough next and SpecSync passthrough output recommend raw specsync approve/answer paths without the chough-wrapper reminder, so newcomers miss the human-gate layer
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
revision: b21817538fea8f5388a2750a4159b44984ece1b5
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T03:54:37Z
updated: 2026-12-14T03:54:37Z
---
# chough next and SpecSync passthrough output recommend raw specsync approve/answer paths without the chough-wrapper reminder, so newcomers miss the human-gate layer

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14): chough next printed raw 'specsync change new/status' lines and the chough change new/answer passthrough JSON's Next lines suggested 'specsync change answer/approve/check' — never reminding that human-decision gates must close through chough's wrappers (chough change approve/ship, checkpoint) where the identity gate lives. The gemini agent followed the printed path verbatim. Leif's ruling (2026-12-14): raw approve trusting --actor is BY DESIGN (agents record their own actors honestly on self-driven runs); the gap is purely that chough-owned output doesn't teach which layer to use when a HUMAN decision is needed

Actual: No layer guidance anywhere in the output; the newcomer cannot know which path carries the human-gate semantics

**Steps:** Trigger: fresh init; follow chough next and passthrough Next lines verbatim

**Expected:** Every chough-owned output that names a raw specsync approve/close-gate path adds one line: human decisions close through the chough wrapper (identity-checked); agents record their own work honestly via the raw path only for self-driven runs

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:54:37Z · Reported (manual report) · by unknown agent (hc t1t7)
