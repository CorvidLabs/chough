---
id: 2026-12-14-dogfood-run-3-chough-on-chough
title: Dogfood run 3, chough on chough
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-14
time: 2026-12-14T06:29:13Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-14-chough-on-chough-affected-paths.md
  - .specsync/archive/changes/2026-12-14-chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready/
record: .chough/archive/sessions/2026-12-14-chough-on-chough-affected-paths.md
actor:
  - terminal: t1t7
---
# Dogfood run 3, chough on chough

Dogfood run 3, chough on chough: fix the affected-paths bootstrap loop filed 2026-12-14 (fresh chough init makes ~30 chough-owned bootstrap files report 'outside the declared paths' in chough change ready, and the ready() fix line grows on every retry). Full chough cycle in chough's own repo; observe and journal the friction of chough-on-chough. Leif's standing direction 2026-12-14 (pi chat 01a26abf): dogfood chough on itself and tob; observe and improve.

Why: leif decided "chough-on-chough scope approval (dogfood run 3): exempt chough's own bootstrap paths (.agents, .chough, .specsync baseline, hi/, INTENT.md, knowledge/, .gitattributes) from the affected-paths outside check in chough change ready (REQ-cli-ready-bootstrap-1, CHECK-1/CHECK-2); the doctor stale-AGENTS.md warning stays a separate candidate; fix line completeness is preserved": "yes" (pi chat session…

Read more: [the story](../../.chough/archive/sessions/2026-12-14-chough-on-chough-affected-paths.md) · [the archived change](../../.specsync/archive/changes/2026-12-14-chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready/)
