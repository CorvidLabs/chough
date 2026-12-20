---
kind: session
id: 2026-12-20-fix-544
aliases: [fix-544]
objective: "Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding."
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Scope approval of fix-544 (relayed approval decisions read as passthrough, not direct approve)
    holds: plan
    drives: approve
    opened: 2026-12-20T05:34:43Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding.

## Goal

Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding.

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-20T05:25:07Z · start · intent → intent · Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding. ^t-177d75
  - revision: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
  - by: unknown agent (hc t27g)
- 2026-12-20T05:34:43Z · gate-opened · intent → intent · Scope approval of fix-544 (relayed approval decisions read as passthrough, not direct approve) ^t-deea83
  - revision: c85e7f9acbd447222c8bd1481b21905c9421d431
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
