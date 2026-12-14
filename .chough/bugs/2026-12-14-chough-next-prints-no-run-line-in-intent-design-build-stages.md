---
kind: bug
id: 2026-12-14-chough-next-prints-no-run-line-in-intent-design-build-stages
aliases: []
title: "chough next prints no Run: line in intent/design/build stages and floods new sessions with unrelated historical observations"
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
created: 2026-12-14T03:52:32Z
updated: 2026-12-14T04:07:38Z
---
# chough next prints no Run: line in intent/design/build stages and floods new sessions with unrelated historical observations

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14): in intent, design and build stages chough next printed only the generic 'Continue <stage>: Read scoped intent...' placeholder with no Run: line, so a newcomer learned chough stage advance only by reading --help; every next call also printed 12 lines of 'Observations needing attention: 587 referenced, not current' plus a Last failure from an unrelated 2026-11-23 session, and chough session list dumped ~124KB of archived-session JSON, drowning whether an active session exists

Actual: No actionable Run: line in three stages; history noise front and center

**Steps:** Trigger: fresh init; new session; chough next at intent/design/build

**Expected:** A Run: line at every stage (even 'run chough stage advance when the artifacts are complete'), and first-run next/session-list output bounded to the active session with history behind a flag

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:52:32Z · Reported (manual report) · by unknown agent (hc t1t7)
- 2026-12-14T04:07:38Z · GEMINI'S DESIGN PROPOSAL (2026-12-14 dialogue): stage-aware Next:/Why:/Run: lines for intent/design/build in stage.rs:1640-1646 (intent: 'ask the human to approve it (chough checkpoint --awaiting-human "Approve intent" --holds intent), then advance to plan (chough stage advance --to plan)'; design: approve prototype+companion, then advance; build: 'Implement within approved scope, record self-driven steps under your own actor, and advance to test'); fix NEW_CYCLE_CHANGE at stage.rs:1128 to hand out 'chough change new' instead of raw 'specsync change new'; add one stderr Next: line on chough change new/answer exit 0 (stdout JSON stays byte-for-byte) pointing at checkpoint --native-change / chough change answer / ready, and naming the human-decision wrapper. Est ~30-40 LOC + snapshot updates. Full proposal in the vault. · by unknown agent (hc t1t7)
