---
kind: session
id: 2026-12-20-fix-544
aliases: [fix-544]
objective: "Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding."
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
pr: ""
criteria: []
requirements: []
cases: [TC-cli-relayed-approval-decision-passthrough-wording]
design: []
files: []
observations: [2026-12-20-tc-cli-relayed-approval-decision-passthrough-wording]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding.

## Goal

Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand. Reword to passthrough phrasing that describes the gate-driven native step and carries the relayed-claim marker adjacency. Cites issue #544 and the fix/524 review finding.

## Where it stands

## Decisions and why

- 0xLeif decided "Scope approval of fix-544 (relayed approval decisions read as passthrough, not direct approve)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 2 (fix-544), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat); recorded by GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated); a relayed claim, not authenticated; ran specsync change approve fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve as 0xLeif
- 0xLeif decided "fix-544 review: passthrough approval wording (REQ-cli-090) — ship or block": "Pass + ship (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-20 10:31 America/Denver, t1x6 interview ('fix-544 review — relayed-approval passthrough wording (REQ-cli-090): ship or block?') relayed to session 2026-12-20-fix-544; suite verified independently by t1x6 (151+5+5 green); waived: 4x B2 materializations + 2x TC-cli-*->REQ-records-009 standing #1195 class); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change review fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve as 0xLeif with verdict pass

## What was verified

- [Ran cargo test --locked --test checkpoint -- --exact a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker for TC-cli-relayed-approval-decision-passthrough-wording: passed (exit 0, tests run 1).](evidence/2026-12-20-tc-cli-relayed-approval-decision-passthrough-wording.md)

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
- 2026-12-20T05:38:26Z · gate-closed · intent → intent · Scope approval of fix-544 (relayed approval decisions read as passthrough, not direct approve) ^t-eab5e8
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - revision: 7d4195b68b1a3de44e72300d720af0bd04bd231e
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve scope (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 2 (fix-544), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated)
    - native: specsync change approve fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
    - actor: 0xLeif
  - by: unknown agent (hc t27g)
- 2026-12-20T17:24:53Z · advance · intent → design ·  ^t-1a7d22
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - revision: 88b17f606c266d2c07cf53e78dd1abb5c5c7cb08
  - by: unknown agent (hc t27g)
- 2026-12-20T17:24:53Z · advance · design → plan ·  ^t-dca41d
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - revision: 88b17f606c266d2c07cf53e78dd1abb5c5c7cb08
  - by: unknown agent (hc t27g)
- 2026-12-20T17:24:53Z · advance · plan → build · native:verifying ^t-f9a192
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - gate: native:verifying
  - revision: 88b17f606c266d2c07cf53e78dd1abb5c5c7cb08
  - by: unknown agent (hc t27g)
- 2026-12-20T17:24:53Z · advance · build → test · native:verifying ^t-7790d7
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - gate: native:verifying
  - revision: 88b17f606c266d2c07cf53e78dd1abb5c5c7cb08
  - by: unknown agent (hc t27g)
- 2026-12-20T17:24:54Z · advance · test → accept · native:verifying ^t-5af240
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - gate: native:verifying
  - revision: 88b17f606c266d2c07cf53e78dd1abb5c5c7cb08
  - by: unknown agent (hc t27g)
- 2026-12-20T17:25:33Z · gate-opened · accept → accept · fix-544 review: passthrough approval wording (REQ-cli-090) — ship or block ^t-450910
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - revision: 1c6bef995c41051cd664b76cbaf5f5f3f552dc2f
  - holds: accept
  - drives: review
  - by: unknown agent (hc t27g)
- 2026-12-20T17:30:56Z · gate-closed · accept → accept · fix-544 review: passthrough approval wording (REQ-cli-090) — ship or block ^t-5b068b
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - revision: 81d24c350496f64a89b1bf5572455ae6d28a4856
  - relayed_by:
    - decided_by: 0xLeif
    - words: Pass + ship (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-20 10:31 America/Denver, t1x6 interview ('fix-544 review — relayed-approval passthrough wording (REQ-cli-090): ship or block?') relayed to session 2026-12-20-fix-544; suite verified independently by t1x6 (151+5+5 green); waived: 4x B2 materializations + 2x TC-cli-*->REQ-records-009 standing #1195 class
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi)
    - summary_digest: b93a8334d07dd6d70e72cb7831cd58fc6ea0b6a36c7f763a0fd71200ea0fb6e6
    - list: 30878b6d9c43
    - native: specsync change review fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
    - actor: 0xLeif
  - by: unknown agent (hc t1x6)
- 2026-12-20T17:30:58Z · advance · accept → done · native:archived ^t-e9d3e8
  - native_change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
  - gate: native:archived
  - revision: 81d24c350496f64a89b1bf5572455ae6d28a4856
  - by: unknown agent (hc t1x6)
