---
kind: bug
id: 2026-12-14-chough-change-ready-s-circular-fix-lines-and-one-error-at-a
aliases: []
title: chough change ready's circular Fix lines and one-error-at-a-time delta schema discovery strand a newcomer (stranger-lens dogfood)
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
# chough change ready's circular Fix lines and one-error-at-a-time delta schema discovery strand a newcomer (stranger-lens dogfood)

**What happened:** Stranger-lens dogfood (gemini-4-neon, 2026-12-14): every incomplete-artifact and delta-shape refusal printed Fix: chough change ready <id> — re-running the command that just failed; the delta schema (## Added -> ### REQUIREMENT <id> -> normative SHALL -> #### Acceptance Criteria, at .specsync/changes/<id>/deltas/<module>.md) was never named, so the agent discovered it one error at a time across 5 refusals; the 'missing: cli' finding never says the delta file path or that the module comes from --spec

Actual: Circular Fix lines + schema discovery by trial and error (5 refusals before a valid delta)

**Steps:** Trigger: fresh init; chough change new; complete the interview; chough change ready with no delta file written yet

**Expected:** ready's findings name the delta file to create and link its schema (or scaffold it), and the Fix line for shape errors points at the file, not back at ready itself

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:52:32Z · Reported (manual report) · by unknown agent (hc t1t7)
- 2026-12-14T04:07:38Z · GEMINI'S DESIGN PROPOSAL (stranger-lens dialogue, 2026-12-14, it read src/ready.rs in a scratch worktree): in approval_findings (ready.rs:439-442) rewrite raw SpecSync fix strings before printing — 'specsync change answer ...' becomes 'chough change answer <id> <question> "<answer>"'; 'specsync change approve ...' becomes 'chough checkpoint --awaiting-human "Approve the scope of <id>" --drives approve' (human decision) or 'specsync change approve <id> --actor "<your-agent-actor>"' (authorized self-driven run only). Plus the missing-delta finding: 'missing delta file .specsync/changes/<id>/deltas/<module>.md for affected spec <module>' with Fix naming the file and the heading grammar (## Added|Modified|Removed + ### REQUIREMENT <REQ-id>|### SPEC SECTION <Heading>). Gemini ranks the missing-delta finding FIRST to ship: smallest diff, largest newcomer-thrash reduction. Full proposal saved to the vault. · by unknown agent (hc t1t7)
