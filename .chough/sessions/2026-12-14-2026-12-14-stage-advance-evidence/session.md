---
kind: session
id: 2026-12-14-2026-12-14-stage-advance-evidence
aliases: [2026-12-14-stage-advance-evidence]
objective: Stage advance test->accept refuses (or records a refused attempt) when the session holds no verification evidence for the change's requirements, closing the honesty hole where next says evidence is required but the advance succeeds anyway (bug 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence, found by gemini stranger-lens run A)
intent_scope: stage
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
pr: ""
criteria: [CHECK-1, CHECK-3]
requirements: []
cases: []
design: []
files: []
observations: [2026-12-15-cargo-test-locked-full-suite-on-the-evidence-gate-working-tree]
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (REQ-cli-077 evidence gate)
    holds: accept
    drives: review
    opened: 2026-12-15T02:29:21Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Stage advance test->accept refuses (or records a refused attempt) when the session holds no verification evidence for the change's requirements, closing the honesty hole where next says evidence is required but the advance succeeds anyway (bug 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence, found by gemini stranger-lens run A)

## Goal

Stage advance test->accept refuses (or records a refused attempt) when the session holds no verification evidence for the change's requirements, closing the honesty hole where next says evidence is required but the advance succeeds anyway (bug 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence, found by gemini stranger-lens run A)

## Where it stands

## Decisions and why

- leif decided "Scope approval for stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (stage-advance evidence gate, CHECK-3)": "yes" (pi chat (this session), message 'yes' answering 'start the stage-advance evidence-enforcement dogfood run', 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change approve stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements as 0xLeif

## What was verified

- [cargo test --locked full suite on the evidence-gate working tree: 1076 passed, 0 failed; new pins cover the refusal, both coverage paths, and the next/refusal agreement, plus the all-cases-passed corner from review](evidence/2026-12-15-cargo-test-locked-full-suite-on-the-evidence-gate-working-tree.md)

## Open threads

## Timeline

- 2026-12-14T23:37:57Z · start · intent → intent · Stage advance test->accept refuses (or records a refused attempt) when the session holds no verification evidence for the change's requirements, closing the honesty hole where next says evidence is required but the advance succeeds anyway (bug 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence, found by gemini stranger-lens run A) ^t-926104
  - revision: ac98726d7f2300e6673c682d00268a3f5aa3f432
  - by: unknown agent (hc t1t7)
- 2026-12-14T23:38:35Z · advance · intent → design ·  ^t-7e7eac
  - revision: ac98726d7f2300e6673c682d00268a3f5aa3f432
  - by: unknown agent (hc t1t7)
- 2026-12-14T23:39:50Z · gate-opened · design → design · Scope approval for stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (stage-advance evidence gate, CHECK-3) ^t-c0d716
  - revision: ac98726d7f2300e6673c682d00268a3f5aa3f432
  - holds: intent
  - drives: approve
  - by: unknown agent (hc t1t7)
- 2026-12-14T23:39:57Z · gate-closed · design → design · Scope approval for stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (stage-advance evidence gate, CHECK-3) ^t-02ebeb
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - revision: ac98726d7f2300e6673c682d00268a3f5aa3f432
  - relayed_by:
    - decided_by: leif
    - words: yes
    - where: pi chat (this session), message 'yes' answering 'start the stage-advance evidence-enforcement dogfood run', 2026-12-14
    - recorded_by: GLM-5.3-Flash orchestrator (pi, omlx)
    - summary_digest: 8f5169089473f784ad7b46fd92b361a556a30bed823e5c90f64bcc8ad5f5c590
    - list: 7df6060caab0
    - native: specsync change approve stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
    - actor: 0xLeif
  - by: unknown agent (hc t1t7)
- 2026-12-15T02:06:07Z · direct-native-write · design → design · stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state stays approved ^t-75c970
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - revision: acc0fa023f80b8051f60df6febcb7f65e436d021
  - direct_write:
    - change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: approved
    - after_state: approved
  - by: unknown agent (hc t1xx)
- 2026-12-15T02:06:07Z · advance · design → plan ·  ^t-a535ba
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - revision: acc0fa023f80b8051f60df6febcb7f65e436d021
  - by: unknown agent (hc t1xx)
- 2026-12-15T02:06:09Z · advance · plan → build · native:verifying ^t-655ed8
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - gate: native:verifying
  - revision: acc0fa023f80b8051f60df6febcb7f65e436d021
  - by: unknown agent (hc t1xx)
- 2026-12-15T02:06:11Z · advance · build → test · native:verifying ^t-bb5eb5
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - gate: native:verifying
  - revision: acc0fa023f80b8051f60df6febcb7f65e436d021
  - by: unknown agent (hc t1xx)
- 2026-12-15T02:29:21Z · gate-opened · test → test · Implementation review of stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (REQ-cli-077 evidence gate) ^t-5efbe6
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - revision: 69642783c330bb3d00373bfd67035a4f779a062e
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1t7)
- 2026-12-15T02:30:43Z · advance · test → accept · native:verifying ^t-e5eae7
  - native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
  - gate: native:verifying
  - revision: 69642783c330bb3d00373bfd67035a4f779a062e
  - by: unknown agent (hc t1x6)
