---
id: 2026-12-19-fix-chough-528-jackdaw-process-audit-wave-1
title: "Fix chough #528 (Jackdaw process audit wave 1)"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-19
time: 2026-12-19T22:00:33Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-fix-528-wave1.md
  - .specsync/archive/changes/2026-12-19-fix-528/
record: .chough/archive/sessions/2026-12-19-fix-528-wave1.md
actor:
  - terminal: t1x6
---
# Fix chough #528 (Jackdaw process audit wave 1)

Fix chough #528 (Jackdaw process audit wave 1); scope batch-approved by Leif: 'I approve whatever you are aligned with on chough and all'

Why: 0xLeif decided "Approve the scope of fix-528-wave1 (chough #528)": "I approve whatever you are aligned with on chough and all" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'I approve whatever you are aligned with on chough and all', 2026-12-18 18:52 America/Denver); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-528 as 0xLeif

Verified: Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink a_refused_check_leaves_an_unreadable_file_alone for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).

Read more: [the story](../../.chough/archive/sessions/2026-12-19-fix-528-wave1.md) · [the archived change](../../.specsync/archive/changes/2026-12-19-fix-528/)
