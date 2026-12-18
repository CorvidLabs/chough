---
id: 2026-12-18-add-branch-aware-session-pickup-in-chough-next-and-session
title: Add branch-aware session pickup in chough next and session resolution
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-18
time: 2026-12-18T14:25:34Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-18-feat-branch-aware-next.md
  - .specsync/archive/changes/2026-12-18-feat-branch-aware-next/
record: .chough/archive/sessions/2026-12-18-feat-branch-aware-next.md
actor:
  - terminal: t1x6
---
# Add branch-aware session pickup in chough next and session resolution

Add branch-aware session pickup in chough next and session resolution (Refs CorvidLabs/jackdaw#368)

Verified: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test sessions --test cli --test checkpoint (149 passed: 9 checkpoint, 78 cli, 62 sessions) all passed

Read more: [the story](../../.chough/archive/sessions/2026-12-18-feat-branch-aware-next.md) · [the archived change](../../.specsync/archive/changes/2026-12-18-feat-branch-aware-next/)
