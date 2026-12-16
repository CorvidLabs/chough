---
kind: session
id: 2026-12-16-fix-session-new-pointer-warning
aliases: [fix-session-new-pointer-warning]
objective: Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
pr: ""
criteria: [DRIVE-3]
requirements: [REQ-cli-037, REQ-history-006]
cases: []
design: []
files: []
observations:
  - 2026-12-16-session-new-pointer-flip-red-first-repro
  - 2026-12-16-tc-history-session-new-pointer-warning
bugs: [2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared]
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Session new warns on stderr and reports previous on pointer flip
summary:
  - "Fixed REQ-history-006 (bug 2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared): chough session new now warns on stderr naming the previous and new session IDs and --session/CHOUGH_SESSION, and includes previous in JSON output when another open session was already active. Verified: tests/sessions.rs 53/53, tests/session_pin.rs 7/7, clippy clean, TC-history-session-new-pointer-warning passed."
---
# Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)

## Goal

Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)

## Where it stands

## Decisions and why

## What was verified

- [Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions session_new_warns_and_reports_previous_when_flipping_active_pointer exited 101 with left: Null vs right: String("2026-12-16-alpha") and no stderr warning.](evidence/2026-12-16-session-new-pointer-flip-red-first-repro.md)
- [Ran cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer for TC-history-session-new-pointer-warning: passed (exit 0).](evidence/2026-12-16-tc-history-session-new-pointer-warning.md)

## Open threads

## Timeline

- 2026-12-16T15:33:46Z · start · intent → intent · Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3) ^t-12b927
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:33:46Z · advance · intent → design · Intent covered by DRIVE-3, REQ-cli-037, and bug 2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared. ^t-e91a88
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:33:46Z · skip · design → plan · CLI stderr warning and JSON field only; no visual or UI changes. ^t-fea393
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:36:32Z · advance · plan → build · Scope approved agent-driven by gemini-4-neon; advancing plan -> build. ^t-9dc013
  - native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
  - gate: native:approved
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:39:01Z · advance · build → test · Build complete: src/sessions.rs, tests/sessions.rs, case file, and changelog fragment ready; clippy and suites green. ^t-3f6ead
  - native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
  - gate: native:verifying
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:39:02Z · advance · test → accept · Test complete: red-first failure and passing TC-history-session-new-pointer-warning recorded. ^t-39f8d7
  - native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
  - gate: native:verifying
  - revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:41:01Z · direct-native-write · accept → accept · session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer's lifecycle records changed outside Chough: state.json removed, approvals.json removed, verification.json removed, verification-attempts.json removed; state verifying → none ^t-6f1219
  - native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
  - revision: b42535f811151e2b0d5a330818ca8e1e434d02af
  - direct_write:
    - change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
    - files:
      - state.json: removed
      - approvals.json: removed
      - verification.json: removed
      - verification-attempts.json: removed
    - before_state: verifying
    - after_state: none
  - by: unknown agent (hc t1x6)
- 2026-12-16T15:41:01Z · advance · accept → done · Agent-driven implementation review pass by gemini-4-neon per Leif 2026-12-15 dogfood self-ship ruling; native change verified, reviewed, and archived. Verdict: pass. ^t-43c513
  - native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
  - gate: native:archived
  - revision: b42535f811151e2b0d5a330818ca8e1e434d02af
  - by: unknown agent (hc t1x6)
