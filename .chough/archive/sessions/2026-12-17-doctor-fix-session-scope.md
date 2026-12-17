---
kind: session
id: 2026-12-17-doctor-fix-session-scope
aliases: [doctor-fix-session-scope]
objective: Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone
stage: done
stage_status: archived
iteration: 1
native_change: scope-doctor-session-sweep-to-the-named-session
criteria: [DRIVE-17]
cases: [TC-cli-doctor-fix-session-scope]
observations: [2026-12-17-tc-cli-doctor-fix-session-scope]
title: Scope chough doctor's session sweep to --session
summary:
  - "doctor --session now accepts an archived story and scopes the finished_session and unfinished_archive findings and fixes to that session; other findings stay repository-wide; an unknown name refuses as refused:session-not-found (REQ-cli-080). Verified: red-first test, doctor 38/38, case TC-cli-doctor-fix-session-scope passed."
closed: 2026-12-17
outcome: done
---
# Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone

## Goal

Scope chough doctor's session sweep (finished_session, unfinished_archive) to the session --session names, an open session or an archived story, so a feature branch's doctor --fix leaves other sessions' cleanups alone

## Where it stands

## Decisions and why

- Kyntrin decided "Implementation review of scope-doctor-session-sweep-to-the-named-session": "Aprovar #480" (Claude project thread decision card, 2026-12-17 01:18:46 UTC, answering 'Aprova o review de implementação do #480 (doctor --fix --session)?'; relayed by the project coordinator session); recorded by claude-code-trlcg; a relayed claim, not authenticated; ran specsync change review scope-doctor-session-sweep-to-the-named-session as Kyntrin with verdict pass

## What was verified

- Ran cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive for TC-cli-doctor-fix-session-scope: passed (exit 0). - e58519bb94fa; limits: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded ^2026-12-17-tc-cli-doctor-fix-session-scope

## Bugs

None.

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
- 2026-12-17T01:22:21Z · gate-closed · accept → accept · Implementation review of scope-doctor-session-sweep-to-the-named-session ^t-ef0a98
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - revision: 6dbcddef443472ac66b37294ba1823b22b2312e4
  - relayed_by:
    - decided_by: Kyntrin
    - words: Aprovar #480
    - where: Claude project thread decision card, 2026-12-17 01:18:46 UTC, answering 'Aprova o review de implementação do #480 (doctor --fix --session)?'; relayed by the project coordinator session
    - recorded_by: claude-code-trlcg
    - native: specsync change review scope-doctor-session-sweep-to-the-named-session
    - actor: Kyntrin
  - by: claude-code (hc trlcg)
- 2026-12-17T01:22:22Z · advance · accept → done · native:archived ^t-4e59f8
  - native_change: scope-doctor-session-sweep-to-the-named-session
  - gate: native:archived
  - revision: 6dbcddef443472ac66b37294ba1823b22b2312e4
  - by: claude-code (hc trlcg)

Closed 2026-12-17: done.

## Receipts

```yaml
receipts:
  - id: 2026-12-17-tc-cli-doctor-fix-session-scope
    claim: "Ran cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive for TC-cli-doctor-fix-session-scope: passed (exit 0)."
    result: passed
    command: cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive
    revision: 091fe723c20c14911e7a9cb285024a4586b6f174
    environment: local
    content: ec346592ea985952381fa7aeb04653b9edd67136494c34a546c3b787a5d8c837
    fingerprint: sha256:e58519bb94fa0352affce719921ce845cb6222a1b4d955823d8973a4fa21663a
    case: TC-cli-doctor-fix-session-scope
    case_digest: f079011c58571e68eacee5ed5d27db0a45e03682347a093dbdf2493894771e36
    criteria: DRIVE-17
    requirements: REQ-cli-080
    limitations: outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected; inherited environment variables were not recorded
    observed: 2026-12-17T00:51:26Z
    duration_seconds: 0
    actor: claude-code (hc trlcg)
```
