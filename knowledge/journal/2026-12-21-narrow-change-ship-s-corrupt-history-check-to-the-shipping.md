---
id: 2026-12-21-narrow-change-ship-s-corrupt-history-check-to-the-shipping
title: Narrow change ship's corrupt-history check to the shipping change's…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T20:26:16Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-fix-411.md
  - .specsync/archive/changes/2026-12-21-fix-411/
record: .chough/archive/sessions/2026-12-21-fix-411.md
actor:
  - agent: claude-code
    terminal: t2gc
---
# Narrow change ship's corrupt-history check to the shipping change's…

Narrow change ship's corrupt-history check to the shipping change's own id, now that SpecSync 6.4.4 isolates another change's broken history, and close #411

Why: Scope of fix-411 approved by claude-code-t2gc on Leif's advance authority in the 2026-12-21 task queue (#411 item); acceptance stays with Leif

Verified: Ran cargo test --locked --test change -- --exact an_unreadable_change_folder_tree_is_never_read_as_absent for TC-cli-an-unreadable-change-folder-tree-refuses: passed (exit 0, tests run 1). - a8d01a2eb85c; limits: inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-21-fix-411.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-fix-411/)
