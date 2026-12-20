---
kind: session
id: 2026-12-20-fix-539
aliases: [fix-539]
objective: "Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo."
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Goal

Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Where it stands

## Decisions and why

- 0xLeif decided "Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 1 (fix-539), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat); recorded by GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated); a relayed claim, not authenticated; ran specsync change approve fix-539-archive-keeps-session-evidence-and-archives-itself-atomically as 0xLeif

## What was verified

## Open threads

## Timeline

- 2026-12-20T05:13:59Z · start · intent → intent · Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo. ^t-305c46
  - revision: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
  - by: unknown agent (hc t27g)
- 2026-12-20T05:34:43Z · gate-opened · intent → intent · Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically) ^t-382412
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t1x6)
- 2026-12-20T05:36:58Z · direct-native-write · intent → intent · fix-539-archive-keeps-session-evidence-and-archives-itself-atomically's lifecycle records changed outside Chough: state.json changed; state stays draft ^t-a33f47
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - direct_write:
    - change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
    - files:
      - state.json: changed
    - before_state: draft
    - after_state: draft
  - by: unknown agent (hc t27g)
- 2026-12-20T05:36:58Z · gate-closed · intent → intent · Scope approval of fix-539 (chough #539: archive keeps session evidence and archives itself atomically) ^t-643fdb
  - native_change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
  - revision: 296c2325685ff2bbe44f263bc612f0b4aa57c71a
  - relayed_by:
    - decided_by: 0xLeif
    - words: Approve scope (Recommended)
    - where: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item 1 (fix-539), 2026-12-19 ~22:33 America/Denver, relayed by t1x6; Leif selected the option himself in his own chat
    - recorded_by: GLM-5.3-Flash-oQ4e-mtp (hc t27g orchestrator; a relayed claim, not authenticated)
    - native: specsync change approve fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
    - actor: 0xLeif
  - by: unknown agent (hc t27g)
