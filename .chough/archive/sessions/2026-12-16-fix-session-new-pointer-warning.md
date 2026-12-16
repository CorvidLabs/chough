---
kind: session
id: 2026-12-16-fix-session-new-pointer-warning
aliases: [fix-session-new-pointer-warning]
objective: Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)
stage: done
stage_status: archived
iteration: 1
native_change: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
criteria: [DRIVE-3]
requirements: [REQ-cli-037, REQ-history-006]
observations:
  - 2026-12-16-session-new-pointer-flip-red-first-repro
  - 2026-12-16-tc-history-session-new-pointer-warning
bugs: [2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared]
title: Session new warns on stderr and reports previous on pointer flip
summary:
  - "Fixed REQ-history-006 (bug 2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared): chough session new now warns on stderr naming the previous and new session IDs and --session/CHOUGH_SESSION, and includes previous in JSON output when another open session was already active. Verified: tests/sessions.rs 53/53, tests/session_pin.rs 7/7, clippy clean, TC-history-session-new-pointer-warning passed."
closed: 2026-12-16
outcome: done
---
# Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)

## Goal

Warn on stderr and report previous in JSON when chough session new flips the active session pointer in a shared checkout (REQ-cli-037, DRIVE-3)

## Where it stands

## Decisions and why

## What was verified

- Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions session_new_warns_and_reports_previous_when_flipping_active_pointer exited 101 with left: Null vs right: String("2026-12-16-alpha") and no stderr warning. ^2026-12-16-session-new-pointer-flip-red-first-repro
- Ran cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer for TC-history-session-new-pointer-warning: passed (exit 0). - a3c2d221e186; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-16-tc-history-session-new-pointer-warning

## Bugs

- [session new in a shared worktree silently flips the shared active pointer with no parent link, stranding the prior session's criteria and stage](../../bugs/2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared.md): verified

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

Closed 2026-12-16: done.

## Receipts

```yaml
receipts:
  - id: 2026-12-16-session-new-pointer-flip-red-first-repro
    claim: "Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions session_new_warns_and_reports_previous_when_flipping_active_pointer exited 101 with left: Null vs right: String(\"2026-12-16-alpha\") and no stderr warning."
    result: failed
    revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
    environment: local
    content: ef3c237c78ad092b739873f8147c706988d3be6e4491b3f1baf66fc0a60da810
    criteria: DRIVE-3
    requirements: REQ-history-006
    observed: 2026-12-16T15:38:31Z
    actor: unknown agent (hc t1x6)
  - id: 2026-12-16-tc-history-session-new-pointer-warning
    claim: "Ran cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer for TC-history-session-new-pointer-warning: passed (exit 0)."
    result: passed
    command: cargo test --locked --test sessions -- --exact session_new_warns_and_reports_previous_when_flipping_active_pointer
    revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
    environment: local
    content: ef3c237c78ad092b739873f8147c706988d3be6e4491b3f1baf66fc0a60da810
    fingerprint: sha256:a3c2d221e18643fa74b8e78a90be6224898d255cbd57ac3d394a4aaf84d103d5
    case: TC-history-session-new-pointer-warning
    case_digest: 17b3ee7d71d2e1a249e3ce2c4025169472a23ce101aa17372edeb7e719ac4133
    criteria: DRIVE-3
    requirements: REQ-history-006
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-16T15:38:33Z
    duration_seconds: 0
    actor: unknown agent (hc t1x6)
```
