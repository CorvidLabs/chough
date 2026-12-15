---
kind: session
id: 2026-12-15-2026-12-15-evidence-gate-self-ship
aliases: [2026-12-15-evidence-gate-self-ship]
objective: "Self-ship the evidence-gate change: the review gate is re-decided agent-driven per Leif's 2026-12-15 ruling (agents record their own decisions with agent actors on dogfood runs and self-ship); change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements"
intent_scope: ""
modules: []
stage: done
stage_status: archived
iteration: 1
callers: []
native_change: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
pr: ""
criteria: [CHECK-3]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: "Self-ship decision per Leif's 2026-12-15 ruling: the change is accepted and finalized; review evidence = qwen4-reviewer BLOCK->fixed + glm53-reviewer PASS; the voided grok record is corrected in this session ledger (archive restored byte-for-byte; no supported archive-correction mechanism); PR to chough main is the remaining step"
---
# Self-ship the evidence-gate change: the review gate is re-decided agent-driven per Leif's 2026-12-15 ruling (agents record their own decisions with agent actors on dogfood runs and self-ship); change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements

## Goal

Self-ship the evidence-gate change: the review gate is re-decided agent-driven per Leif's 2026-12-15 ruling (agents record their own decisions with agent actors on dogfood runs and self-ship); change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-15T04:26:54Z · start · intent → intent · Self-ship the evidence-gate change: the review gate is re-decided agent-driven per Leif's 2026-12-15 ruling (agents record their own decisions with agent actors on dogfood runs and self-ship); change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements ^t-6bb257
  - revision: 338252644f436aaf5bdf795cbc12a4e35a94d688
  - by: unknown agent (hc t1t7)

## Corrections

- VOIDED RECORD (2026-12-15, recorded by GLM-5.3-Flash orchestrator pi): the review-gate decision on stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements — relayed by grok, recorded by grok, verdict pass as 0xLeif — is void. Leif's cited words ("you were supposed to drive and dogfood yourself and not have me approve stuff") are standing policy feedback, not a verdict on that gate. Ruling confirmed by Leif in pi chat 2026-12-15: agents record their own decisions with agent actors on dogfood runs and self-ship; the gate is re-decided agent-driven. Review evidence stands (qwen4-reviewer BLOCK->fixed; glm53-reviewer PASS). NOTE: the void was first written into the archived change's approvals.json by hand; SpecSync's archive integrity check refused the edit (archived artifacts are immutable), so the correction lives here instead — filed as a dogfood finding: no supported mechanism exists to append a correction to an archived change's ledger.

## HI provenance

- CHECK-3's criterion line (hi/check.md: "stage advance test->accept refuses when the session holds no verification evidence covering the change's requirements: the gate chough's own next output advertises is the gate the advance enforces") is grounded in Leif's consent chain, not agent-invented: the underlying bug (stage-advance-test-accept-succeeds-with-zero-test-evidence) was found by gemini stranger-lens run A on Leif's standing dogfood direction; Leif typed a plain "yes" in pi chat to start the evidence-enforcement dogfood run (scope approval, recorded 2026-12-14 with his words and citation); the criterion wording falls under Leif's 2026-12-15 ruling in pi chat ("you were supposed to drive and dogfood yourself and not have me approve stuff") — agents drive and record their own dogfood work, so the agent-worded criterion line stands under that ruling.
