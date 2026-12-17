---
kind: session
id: 2026-12-17-fix-474
aliases: [fix-474]
objective: "Several open sessions with no pointer refuse naming session use, session new and session close, with a bounded id list (REQ-cli-037, #474)"
intent_scope: ""
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: ""
pr: ""
criteria: [DRIVE-3]
requirements: []
cases: []
design: []
files: []
observations: [2026-12-17-tc-cli-several-open-sessions-hint]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Several open sessions with no pointer refuse naming session use, session new and session close, with a bounded id list (REQ-cli-037, #474)

## Goal

Several open sessions with no pointer refuse naming session use, session new and session close, with a bounded id list (REQ-cli-037, #474)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test sessions -- --exact several_open_sessions_without_a_pointer_name_every_way_on for TC-cli-several-open-sessions-hint: passed (exit 0).](evidence/2026-12-17-tc-cli-several-open-sessions-hint.md)

## Open threads

## Timeline

- 2026-12-17T00:55:58Z · start · intent → intent · Several open sessions with no pointer refuse naming session use, session new and session close, with a bounded id list (REQ-cli-037, #474) ^t-686cec
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:55:58Z · advance · intent → design ·  ^t-5011a6
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:55:58Z · skip · design → plan · CLI message only, nothing visual ^t-a77672
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
