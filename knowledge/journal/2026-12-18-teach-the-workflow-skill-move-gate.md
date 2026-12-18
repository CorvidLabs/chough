---
id: 2026-12-18-teach-the-workflow-skill-move-gate
title: Teach the workflow skill --move-gate
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-18
time: 2026-12-18T14:28:04Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-18-fix-512.md
  - .specsync/archive/changes/2026-12-18-fix-512/
record: .chough/archive/sessions/2026-12-18-fix-512.md
actor:
  - terminal: t1x6
---
# Teach the workflow skill --move-gate

Teach the workflow skill --move-gate, explicit --holds and the Stage lag line (#512)

Verified: cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test skill_releases (8 passed) --test cli (78 passed) --test checkpoint (9 passed) all passed

Read more: [the story](../../.chough/archive/sessions/2026-12-18-fix-512.md) · [the archived change](../../.specsync/archive/changes/2026-12-18-fix-512/)
