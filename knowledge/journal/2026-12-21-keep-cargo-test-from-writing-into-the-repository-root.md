---
id: 2026-12-21-keep-cargo-test-from-writing-into-the-repository-root
title: Keep cargo test from writing into the repository root
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T20:56:14Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-fix-562.md
  - .specsync/archive/changes/2026-12-21-fix-562/
record: .chough/archive/sessions/2026-12-21-fix-562.md
actor:
  - agent: claude-code
    terminal: t2gc
---
# Keep cargo test from writing into the repository root

Keep cargo test from writing into the repository root, so the verify lane runs end to end again, and close #562

Why: 0xLeif decided "Implementation review of fix-562": "merge #564 and accept #562, keep going" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request for #562); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-562 as 0xLeif with verdict pass

Verified: Ran cargo test --locked --test output_safety -- --exact a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root for TC-records-sweep-runs-inside-its-copy: passed (exit 0, tests run 1). - ccd030bc05ad; limits: inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-21-fix-562.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-fix-562/)
