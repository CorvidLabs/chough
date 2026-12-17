---
kind: session
id: 2026-12-17-fix-w3-lane-restore
aliases: [fix-w3-lane-restore]
objective: Validate required-lane pref and surface runnable lane command (#384), add stale canonical restore hint (#444), and name ship in change --help
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-w3-lane-restore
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
# Validate required-lane pref and surface runnable lane command (#384), add stale canonical restore hint (#444), and name ship in change --help

## Goal

Validate required-lane pref and surface runnable lane command (#384), add stale canonical restore hint (#444), and name ship in change --help

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-17T21:00:45Z · start · intent → intent · fix-w3-lane-restore ^t-5c999b
  - revision: f720b68f807e51db90dd53a40ca1ff5a803231d2
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:13Z · direct-native-write · intent → intent · fix-w3-lane-restore's lifecycle records changed outside Chough: state.json changed, approvals.json changed, review.json added, review-attempts.json added, verification.json added, verification-attempts.json added; state draft → verifying ^t-1124cb
  - native_change: fix-w3-lane-restore
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - direct_write:
    - change: fix-w3-lane-restore
    - files:
      - state.json: changed
      - approvals.json: changed
      - review.json: added
      - review-attempts.json: added
      - verification.json: added
      - verification-attempts.json: added
    - before_state: draft
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:13Z · advance · intent → design ·  ^t-67a58b
  - native_change: fix-w3-lane-restore
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:13Z · skip · design → plan · No design changes; cherry-picking 5 reviewed Wave 3 fixes ^t-686ff8
  - native_change: fix-w3-lane-restore
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:15Z · advance · plan → build · native:verifying ^t-496110
  - native_change: fix-w3-lane-restore
  - gate: native:verifying
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:16Z · advance · build → test · native:verifying ^t-519485
  - native_change: fix-w3-lane-restore
  - gate: native:verifying
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:09:18Z · advance · test → accept · native:verifying ^t-f45d6f
  - native_change: fix-w3-lane-restore
  - gate: native:verifying
  - revision: 57090ef5912ff0a4390b61100c2e0d167275861c
  - by: unknown agent (hc t1x6)
- 2026-12-17T21:11:13Z · advance · accept → done · native:archived ^t-ba4e94
  - native_change: fix-w3-lane-restore
  - gate: native:archived
  - revision: 63449d79240e2f93d34dd56dc5e8103deef0e4c1
  - by: unknown agent (hc t1x6)
