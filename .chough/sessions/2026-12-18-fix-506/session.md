---
kind: session
id: 2026-12-18-fix-506
aliases: [fix-506]
objective: "Keep a gate opened while the session lags at intent from trapping it: warn on native/stage drift and let a gate move to another stage without withdrawing it (#506)"
intent_scope: ""
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: fix-506
pr: ""
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-030]
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Scope approval of fix-506 by Kyn
    holds: plan
    drives: approve
    opened: 2026-12-18T01:52:33Z
run_consents: []
next: Continue plan
---
# Keep a gate opened while the session lags at intent from trapping it: warn on native/stage drift and let a gate move to another stage without withdrawing it (#506)

## Goal

Keep a gate opened while the session lags at intent from trapping it: warn on native/stage drift and let a gate move to another stage without withdrawing it (#506)

## Where it stands

## Decisions and why

- Kyntrin decided "Scope choice for #506: which of the issue's four fixes this change carries": "Topo." (Claude project chat, 2026-12-18T01:49Z, answering the question 'Topa 1+2+3, com a 4 em issue?' (fixes 1 drift warning, 2 narrow --drives/--holds refusal, 3 --move-gate in this change; fix 4 to its own issue); relayed by the project coordinator); recorded by claude-code; a relayed claim, not authenticated
- Scope of #506: fixes 1 (warn on native/stage drift), 2 narrow (refuse --drives approve/review whose default holds is not plan/accept without explicit --holds) and 3 (checkpoint --move-gate); fix 4 (gate-withdrawn Timeline kind) goes to its own issue

## What was verified

## Open threads

## Timeline

- 2026-12-18T01:45:29Z · start · intent → intent · fix-506 ^t-d6a890
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - by: claude-code
- 2026-12-18T01:45:57Z · gate-opened · intent → intent · Scope choice for #506: which of the issue's four fixes this change carries ^t-c96132
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - holds: intent
  - drives: none
  - by: claude-code
- 2026-12-18T01:49:09Z · gate-closed · intent → intent · Scope choice for #506: which of the issue's four fixes this change carries ^t-754963
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - relayed_by:
    - decided_by: Kyn
    - words: Topo.
    - where: Claude project chat, 2026-12-18T01:49Z, answering the question 'Topa 1+2+3, com a 4 em issue?' (fixes 1 drift warning, 2 narrow --drives/--holds refusal, 3 --move-gate in this change; fix 4 to its own issue); relayed by the project coordinator
    - recorded_by: claude-code
  - by: claude-code
- 2026-12-18T01:49:20Z · advance · intent → design ·  ^t-0d8696
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - by: claude-code
- 2026-12-18T01:49:20Z · skip · design → plan · CLI-only change: no visuals or interactions ^t-6212da
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - by: claude-code
- 2026-12-18T01:52:33Z · gate-opened · plan → plan · Scope approval of fix-506 by Kyn ^t-607c74
  - native_change: fix-506
  - revision: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
  - holds: plan
  - drives: approve
  - by: claude-code
