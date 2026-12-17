---
id: 2026-12-17-several-open-sessions-with-no-pointer-refuse-naming-session
title: Several open sessions with no pointer refuse naming session use
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T01:22:20Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-474.md
  - .specsync/archive/changes/2026-12-17-fix-474/
record: .chough/archive/sessions/2026-12-17-fix-474.md
actor:
  - agent: claude-code
---
# Several open sessions with no pointer refuse naming session use

Several open sessions with no pointer refuse naming session use, session new and session close, with a bounded id list (REQ-cli-037, #474)

Why: Kyntrin decided "Approve scope of fix-474": "Approve fix-474 scope" (Orch session chat (Claude Desktop), relayed by Orch, 2026-12-16); recorded by claude-code-chough; a relayed claim, not authenticated; ran specsync change approve fix-474 as Kyntrin

Verified: Ran cargo test --locked --test sessions -- --exact several_open_sessions_without_a_pointer_name_every_way_on for TC-cli-several-open-sessions-hint: passed (exit 0). - a7281135d128; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-474.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-474/)
