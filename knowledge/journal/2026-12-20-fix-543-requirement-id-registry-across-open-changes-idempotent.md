---
id: 2026-12-20-fix-543-requirement-id-registry-across-open-changes-idempotent
title: "Fix 543: requirement-ID registry across open changes + idempotent…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T03:00:22Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-fix-543.md
  - .specsync/archive/changes/2026-12-20-fix-543/
record: .chough/archive/sessions/2026-12-19-fix-543.md
actor:
  - terminal: t1x6
---
# Fix 543: requirement-ID registry across open changes + idempotent…

Fix 543: requirement-ID registry across open changes + idempotent checkpoint --close-gate

Why: 0xLeif decided "Approve the scope of fix-543: REQ-cli-087 (ready/new compare delta REQ ids against open changes + tracked max, refuse on collision naming the conflicting change) and REQ-cli-088 (idempotent checkpoint --close-gate on already-closed gates with an already-closed-by line, no record rewrite)": "I approve and yes let's try those" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, 2026-12-19 12:29 America/Denver — Leif approved the wave-2 batch plan (t27g orch-tools report read into chat: batch 1 = chough #543, spec-sync #1190/#1193, hi #28 rider); this gate's scope matches the plan item verbatim (REQ-ID registry + idempotent close-gate); REQ allocations 087/088 verified senior-wins vs open branches' 083-086); recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi); a relayed claim, not authenticated; ran specsync change approve fix-543 as 0xLeif

Read more: [the story](../../.chough/archive/sessions/2026-12-19-fix-543.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-543/)
