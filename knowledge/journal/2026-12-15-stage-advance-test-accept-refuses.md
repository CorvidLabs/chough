---
id: 2026-12-15-stage-advance-test-accept-refuses
title: Stage advance test->accept refuses
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-15
time: 2026-12-15T02:33:05Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-14-2026-12-14-stage-advance-evidence.md
  - .specsync/archive/changes/2026-12-15-stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements/
record: .chough/archive/sessions/2026-12-14-2026-12-14-stage-advance-evidence.md
actor:
  - terminal: t1x6
---
# Stage advance test-\>accept refuses

Stage advance test->accept refuses (or records a refused attempt) when the session holds no verification evidence for the change's requirements, closing the honesty hole where next says evidence is required but the advance succeeds anyway (bug 2026-12-14-stage-advance-test-accept-succeeds-with-zero-test-evidence, found by gemini stranger-lens run A)

Why: leif decided "Scope approval for stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements (stage-advance evidence gate, CHECK-3)": "yes" (pi chat (this session), message 'yes' answering 'start the stage-advance evidence-enforcement…

Verified: cargo test --locked full suite on the evidence-gate working tree: 1076 passed, 0 failed; new pins cover the refusal, both coverage paths, and the next/refusal agreement, plus the all-cases-passed corner…

Read more: [the story](../../.chough/archive/sessions/2026-12-14-2026-12-14-stage-advance-evidence.md) · [the archived change](../../.specsync/archive/changes/2026-12-15-stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements/)
