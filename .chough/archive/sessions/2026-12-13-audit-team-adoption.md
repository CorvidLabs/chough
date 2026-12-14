---
kind: session
id: 2026-12-13-audit-team-adoption
aliases: [audit-team-adoption]
objective: "Review chough for team adoption by CorvidLabs cloud agents (Linux, daily dogfood, no private-vault access): hardening-only findings across Linux readiness, cold-start onboarding, multi-agent governance integrity and doctor/docs gaps; every finding filed as a chough bug or evidence with a repro or code citation; no new features; nothing merged. Source: Leif dispatch in pi chat session 01a26b42-6458-764a-916d-e29f82d19fd6, 2026-12-13."
stage: done
stage_status: archived
iteration: 1
no_native_change: "The audit session is findings-only by dispatch: every finding was filed as a chough bug or evidence record, no product change, no delta to verify — the deliverables are the bug records themselves (now all closed with outcome notes / retraction)."
closed: 2026-12-14
outcome: done
---
# Review chough for team adoption by CorvidLabs cloud agents (Linux, daily dogfood, no private-vault access): hardening-only findings across Linux readiness, cold-start onboarding, multi-agent governance integrity and doctor/docs gaps; every finding filed as a chough bug or evidence with a repro or code citation; no new features; nothing merged. Source: Leif dispatch in pi chat session 01a26b42-6458-764a-916d-e29f82d19fd6, 2026-12-13.

## Goal

Review chough for team adoption by CorvidLabs cloud agents (Linux, daily dogfood, no private-vault access): hardening-only findings across Linux readiness, cold-start onboarding, multi-agent governance integrity and doctor/docs gaps; every finding filed as a chough bug or evidence with a repro or code citation; no new features; nothing merged. Source: Leif dispatch in pi chat session 01a26b42-6458-764a-916d-e29f82d19fd6, 2026-12-13.

## Where it stands

- Area 1 Linux readiness: verified CI matrix (ubuntu x86_64 + macos), fs4 advisory locking on checkpoint.lock, renameat2 falling back to write_in_place O_EXCL, cross-platform stop_tree, FIFO O_NONBLOCK and exFAT handling, cross-platform tools and install docs. Solid. Filed the aarch64 CI-coverage gap.
- Area 3 governance: relayed gate approvals are unauthenticated by design and chough doctor never audits them; decided-by must resolve to a configured human (a real control) but the claim itself is unverifiable. Filed the bug.
- Area 2 onboarding: init, session new and next are smooth; init installs the skill for six agent hosts. Minor friction: next asks for criterion binding with no guidance when no HI criterion matches ad-hoc review work.
- Area 4 hardening: doctor works (flags finished_session); every documented command exists (no contradictions); error messages are detailed and actionable; slow hot-command paths are real on main and already addressed by the in-flight perf/hot-command-latency PR, so not a new finding.
- Area 2/3: traced init-session-new-next in a fresh repo and confirmed criterion binding accepts fabricated IDs (format check only, records.rs:297) and dead-ends without HI (stage.rs:1423); filed the bug.

## Decisions and why

## What was verified

## Bugs

- [relayed gate approvals are unauthenticated and never audited](../../bugs/2026-12-13-relayed-gate-approvals-are-unauthenticated-and-never-audited.md): wont-fix
- [Linux aarch64 has no hosted CI coverage](../../bugs/2026-12-13-linux-aarch64-has-no-hosted-ci-coverage.md): wont-fix
- [criterion binding accepts fabricated IDs and dead-ends without HI](../../bugs/2026-12-13-criterion-binding-accepts-fabricated-ids-and-dead-ends-without.md): wont-fix
- [Local Linux verify lane blocked by a dev-user leak false positive in the records case file](../../bugs/2026-12-13-local-linux-verify-lane-blocked-by-a-dev-user-leak-false.md): wont-fix

## Open threads

## Timeline

- 2026-12-13T17:26:50Z · start · intent → intent · Review chough for team adoption by CorvidLabs cloud agents (Linux, daily dogfood, no private-vault access): hardening-only findings across Linux readiness, cold-start onboarding, multi-agent governance integrity and doctor/docs gaps; every finding filed as a chough bug or evidence with a repro or code citation; no new features; nothing merged. Source: Leif dispatch in pi chat session 01a26b42-6458-764a-916d-e29f82d19fd6, 2026-12-13. ^t-d4277d
  - revision: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
  - by: unknown agent (hc t1vk)
- 2026-12-14T01:00:38Z · advance · intent → design ·  ^t-c02652
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)
- 2026-12-14T01:00:38Z · advance · design → plan ·  ^t-5838f8
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)
- 2026-12-14T01:00:40Z · advance · plan → build · ungated:no-native-change-required ^t-3614aa
  - gate: ungated:no-native-change-required
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)
- 2026-12-14T01:00:42Z · advance · build → test · ungated:no-native-change-required ^t-68dd4b
  - gate: ungated:no-native-change-required
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)
- 2026-12-14T01:00:42Z · advance · test → accept · ungated:no-native-change-required ^t-25556d
  - gate: ungated:no-native-change-required
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)
- 2026-12-14T01:00:42Z · advance · accept → done · ungated:no-native-change-required ^t-d05390
  - gate: ungated:no-native-change-required
  - revision: 1c79b50997d6c6788923528763bb32340b35a54a
  - by: unknown agent (hc t1t7)

Closed 2026-12-14: done.

## Receipts

```yaml
receipts: []
```
