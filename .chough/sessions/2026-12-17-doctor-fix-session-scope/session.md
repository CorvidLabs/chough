---
kind: session
id: 2026-12-17-doctor-fix-session-scope
aliases: [doctor-fix-session-scope]
objective: Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: scope-doctor-session-sweep-to-the-named-session
pr: ""
criteria: [DRIVE-17]
requirements: []
cases: [TC-cli-doctor-fix-session-scope]
design: []
files: []
observations: [2026-12-17-tc-cli-doctor-fix-session-scope]
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of scope-doctor-session-sweep-to-the-named-session
    holds: accept
    drives: review
    opened: 2026-12-17T00:51:27Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Scope chough doctor's session sweep to --session
summary:
  - "doctor --session now accepts an archived story and scopes the finished_session and unfinished_archive findings and fixes to that session; other findings stay repository-wide; an unknown name refuses as refused:session-not-found (REQ-cli-080). Verified: red-first test, doctor 38/38, case TC-cli-doctor-fix-session-scope passed."
---
# Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone

## Goal

Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive for TC-cli-doctor-fix-session-scope: passed (exit 0).](evidence/2026-12-17-tc-cli-doctor-fix-session-scope.md)

## Open threads

## Timeline

- 2026-12-17T00:47:40Z · start · intent → intent · Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone ^t-afb4a3
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:47:41Z · advance · intent → design · Intent held by DRIVE-17 and REQ-cli-037; a narrower --fix scope, no new intent ^t-a4373a
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:47:41Z · skip · design → plan · CLI behavior only; no visuals or interactions ^t-bbdec3
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:48:44Z · advance · plan → build · native:approved ^t-e79b2c
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:51:19Z · advance · build → test · native:approved ^t-c42db6
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:51:27Z · advance · test → accept · native:verifying ^t-a0df43
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - gate: native:verifying
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:51:27Z · gate-opened · accept → accept · Implementation review of scope-doctor-session-sweep-to-the-named-session ^t-f52b0a
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - holds: accept
  - drives: review
  - by: claude-code (hc trlcg)
