---
id: 2026-12-18-keep-a-gate-opened-while-the-session-lags-at-intent-from
title: Keep a gate opened while the session lags at intent from trapping it
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-18
time: 2026-12-18T03:22:55Z
kind: shipped
links:
  - 513
  - .chough/archive/sessions/2026-12-18-fix-506.md
  - .specsync/archive/changes/2026-12-18-fix-506/
record: .chough/archive/sessions/2026-12-18-fix-506.md
actor:
  - agent: claude-code
---
# Keep a gate opened while the session lags at intent from trapping it

Keep a gate opened while the session lags at intent from trapping it: warn on native/stage drift and let a gate move to another stage without withdrawing it (#506)

Why: Kyntrin decided "Scope choice for #506: which of the issue's four fixes this change carries": "Topo." (Claude project chat, 2026-12-18T01:49Z, answering the question 'Topa 1+2+3, com a 4 em issue?' (fixes 1 drift warning, 2 narrow --drives/--holds refusal, 3 --move-gate in this change; fix 4 to its own issue); relayed by the project coordinator); recorded by claude-code; a relayed claim, not authenticated

Verified: Ran cargo test --locked --test change -- --exact change_check_names_the_lag_and_the_gate_to_move for TC-cli-stage-lag-after-check: passed (exit 0, tests run 1). - 4a81c877e4e4; limits: inherited environment variables were not recorded

Read more: the pull request 513 · [the story](../../.chough/archive/sessions/2026-12-18-fix-506.md) · [the archived change](../../.specsync/archive/changes/2026-12-18-fix-506/)
