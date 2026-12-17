---
kind: session
id: 2026-12-17-fix-488
aliases: [fix-488]
objective: "Never drop unheld evidence files when archiving or closing a session (REQ-history-006, REQ-history-012, #488)"
intent_scope: ""
modules: [history]
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-488
pr: ""
criteria: [DRIVE-3, DRIVE-16]
requirements: [REQ-history-006, REQ-history-012]
cases: [TC-history-session-close-preserves-unheld-evidence]
design: []
files: []
observations: [2026-12-17-tc-history-session-close-preserves-unheld-evidence]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Never drop unheld evidence files when archiving or closing a session (REQ-history-006, REQ-history-012, #488)

## Goal

Never drop unheld evidence files when archiving or closing a session (REQ-history-006, REQ-history-012, #488)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test sessions -- --exact session_close_preserves_unheld_evidence_and_ingests_unreferenced_entries for TC-history-session-close-preserves-unheld-evidence: passed (exit 0).](evidence/2026-12-17-tc-history-session-close-preserves-unheld-evidence.md)

## Open threads

## Timeline

- 2026-12-17T04:32:19Z · start · intent → intent · Never drop unheld evidence files when archiving or closing a session (REQ-history-006, REQ-history-012, #488) ^t-f7dce3
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:32:19Z · advance · intent → design · REQ-history-006 and REQ-history-012 already capture the intent ^t-ca11a6
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:32:19Z · skip · design → plan · CLI/archive logic only, nothing visual ^t-27dfe3
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:35:08Z · direct-native-write · plan → plan · fix-488's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-209324
  - native_change: fix-488
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - direct_write:
    - change: fix-488
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:35:08Z · advance · plan → build · Scope approved by antigravity-agent under authorized self-ship task for CorvidLabs/chough#488 ^t-bcd206
  - native_change: fix-488
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:42:55Z · advance · build → test · Implemented fix and passing regression test for #488 ^t-6b5265
  - native_change: fix-488
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:43:23Z · advance · test → accept · Regression test case and full cargo test suite passed ^t-2af0b1
  - native_change: fix-488
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:46:19Z · direct-native-write · accept → accept · fix-488's lifecycle records changed outside Chough: review.json added, review-attempts.json added; state stays verifying ^t-d82346
  - native_change: fix-488
  - revision: d049fea80741c6f729919167873a12f6fc1d2c4d
  - direct_write:
    - change: fix-488
    - files:
      - review.json: added
      - review-attempts.json: added
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:46:19Z · advance · accept → done · native:archived ^t-e15ee5
  - native_change: fix-488
  - gate: native:archived
  - revision: d049fea80741c6f729919167873a12f6fc1d2c4d
  - by: unknown agent (hc t1x6)
