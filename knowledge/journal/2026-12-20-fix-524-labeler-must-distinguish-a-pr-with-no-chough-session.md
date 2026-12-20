---
id: 2026-12-20-fix-524-labeler-must-distinguish-a-pr-with-no-chough-session
title: "Fix #524: labeler must distinguish a PR with no Chough session from…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T16:49:18Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-fix-524-labeler-no-session.md
  - .specsync/archive/changes/2026-12-20-fix-524-labeler-no-session/
record: .chough/archive/sessions/2026-12-19-fix-524-labeler-no-session.md
actor:
  - terminal: t27g
---
# Fix #524: labeler must distinguish a PR with no Chough session from…

Fix #524: labeler must distinguish a PR with no Chough session from a session with no stage, and the workflow must warn

Why: Scope approval recorded at the session gate by the coordinator on Leif's verbatim pi-chat words: 0xLeif decided "Approve the scope of fix-524-labeler-no-session": "ok i approve all", citation: pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, message 'ok i approve all', 2026-12-18 18:23 America/Denver; recorded by GLM-5.3-Flash-oQ4e-mtp (glm53-orchestrator, pi) at 2026-12-19T01:25:46Z through chough checkpoint --close-gate, whose passthrough drives the native approval as the relayed actor; no direct specsync change approve was run by hand; a relayed claim, not…

Verified: Ran cargo test --locked --test github_labels -- --exact the_template_follows_the_main_stages_and_chough_runs_that_copy for TC-cli-labeler-installed-copies-stay-identical: passed (exit 0, tests run 1).

Read more: [the story](../../.chough/archive/sessions/2026-12-19-fix-524-labeler-no-session.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-524-labeler-no-session/)
