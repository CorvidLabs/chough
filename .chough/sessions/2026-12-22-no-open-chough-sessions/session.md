---
kind: session
id: 2026-12-22-no-open-chough-sessions
aliases: [no-open-chough-sessions]
objective: CI refuses a pull request that still carries an unfinished Chough session
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: no-open-chough-sessions
pr: ""
criteria: [DRIVE-30]
requirements: []
cases: []
design: []
files: []
observations: [2026-12-22-test-chough-sessions-sh-passed-the-script-failed-on-main]
bugs: []
blockers: []
waiting_on_human:
  - gate: Review no-open-chough-sessions
    holds: accept
    drives: review
    opened: 2026-12-22T21:16:28Z
run_consents: []
next: Continue accept
---
# CI refuses a pull request that still carries an unfinished Chough session

## Goal

CI refuses a pull request that still carries an unfinished Chough session

## Where it stands

## Decisions and why

- 0xLeif decided "Approve the scope of no-open-chough-sessions": "yes and yes" (Claude Code session 2026-12-22, answering: do you agree with that sentence, and want me to build the check in both repos and open PRs for your review?); recorded by claude-code; a relayed claim, not authenticated; native approval driven by the gate close as 0xLeif (relayed: human words quoted above, recorded by claude-code; a relayed claim, not authenticated)

## What was verified

- [test-chough-sessions.sh passed; the script failed on main before #587, naming all 8 sessions; 67 docs, package and spec-split tests passed](evidence/2026-12-22-test-chough-sessions-sh-passed-the-script-failed-on-main.md)

## Open threads

## Timeline

- 2026-12-22T21:06:14Z · start · intent → intent · CI refuses a pull request that still carries an unfinished Chough session ^t-76bded
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:14Z · advance · intent → design ·  ^t-da9f9a
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:14Z · skip · design → plan · CI check only; nothing visual ^t-3ac22a
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:43Z · gate-opened · plan → plan · Approve the scope of no-open-chough-sessions ^t-8ab1c4
  - native_change: no-open-chough-sessions
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - holds: plan
  - drives: approve
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:43Z · gate-closed · plan → plan · Approve the scope of no-open-chough-sessions ^t-9420c1
  - native_change: no-open-chough-sessions
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - relayed_by:
    - decided_by: 0xLeif
    - words: yes and yes
    - where: Claude Code session 2026-12-22, answering: do you agree with that sentence, and want me to build the check in both repos and open PRs for your review?
    - recorded_by: claude-code
    - native: specsync change approve no-open-chough-sessions
    - actor: 0xLeif
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:46Z · advance · plan → build · native:approved ^t-39ee18
  - native_change: no-open-chough-sessions
  - gate: native:approved
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:46Z · advance · build → test · native:approved ^t-69de5d
  - native_change: no-open-chough-sessions
  - gate: native:approved
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:06:47Z · advance · test → accept · native:approved ^t-7a9fde
  - native_change: no-open-chough-sessions
  - gate: native:approved
  - revision: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
  - by: claude-code (hc t2hr)
- 2026-12-22T21:16:28Z · gate-opened · accept → accept · Review no-open-chough-sessions ^t-ebae53
  - native_change: no-open-chough-sessions
  - revision: 802dd6f6d72e59220d86ce3b35585bb0f9f09cd3
  - holds: accept
  - drives: review
  - by: claude-code (hc t2hr)
