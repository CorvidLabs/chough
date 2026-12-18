---
id: 2026-12-18-mark-gates-cleared-by-clear-awaiting-human-as-withdrawn-in
title: Mark gates cleared by --clear-awaiting-human as withdrawn in…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-18
time: 2026-12-18T03:23:29Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-18-fix-508-withdrawn-gate.md
  - .specsync/archive/changes/2026-12-18-fix-508-withdrawn-gate/
record: .chough/archive/sessions/2026-12-18-fix-508-withdrawn-gate.md
actor:
  - terminal: t1x6
---
# Mark gates cleared by --clear-awaiting-human as withdrawn in…

Mark gates cleared by --clear-awaiting-human as withdrawn in Timeline so they never read as human decisions (#508)

Verified: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, cargo test --locked --bin chough (139 passed), and integration tests (checkpoint, relay, gates, sessions, stages, doctor, timing, cli, changelog) all passed

Read more: [the story](../../.chough/archive/sessions/2026-12-18-fix-508-withdrawn-gate.md) · [the archived change](../../.specsync/archive/changes/2026-12-18-fix-508-withdrawn-gate/)
