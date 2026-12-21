---
id: 2026-12-21-pin-hi-1-0-0-across-ci
title: Pin hi 1.0.0 across CI
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T22:04:45Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-hi-1-0-0-pin.md
  - .specsync/archive/changes/2026-12-21-hi-1-0-0-pin/
record: .chough/archive/sessions/2026-12-21-hi-1-0-0-pin.md
actor:
  - agent: claude-code
    terminal: t2gc
---
# Pin hi 1.0.0 across CI

Pin hi 1.0.0 across CI, docs and tests (was 0.8.0) for chough 1.0.0 (#231)

Why: 0xLeif decided "Implementation review of hi-1-0-0-pin": "yes" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request naming the hi 1.0.0 pin change (pinned hi 0.8.0 to 1.0.0 in CI, docs and tests, and hi 1.0's hi export sentence in hi/AGENTS.md; list 78e79082df4d, gate 1)); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review hi-1-0-0-pin as 0xLeif with verdict pass

Verified: Ran cargo test --locked --test package -- --exact versions_agree_across_readme_agents_ci_and_specsync_config for TC-cli-0110: passed (exit 0, tests run 1). - b3cecc3b8160; limits: inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-21-hi-1-0-0-pin.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-hi-1-0-0-pin/)
