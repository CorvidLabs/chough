---
kind: session
id: 2026-12-17-accept-self-ship-recovery
aliases: [accept-self-ship-recovery]
objective: "Document the dogfood self-ship recovery path in the accept reference: on a repo with no configured human, an open review gate is withdrawn with --clear-awaiting-human and the agent's own review under recorded standing authority closes the change"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: document-the-self-ship-recovery-path-at-accept
pr: ""
criteria: [FLOW-16]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
title: Document the self-ship recovery at accept
summary:
  - "The accept reference names the recovery for a repository with no configured human and an open review gate: clear the gate, record the agent's own review under a standing authority, ship, advance with a reason. The 0.6.5 accept.md digest is known-outdated and the skill-release fixture is re-pinned. Verified: skill_releases, docs and optional tests green."
---
# Document the dogfood self-ship recovery path in the accept reference: on a repo with no configured human, an open review gate is withdrawn with --clear-awaiting-human and the agent's own review under recorded standing authority closes the change

## Goal

Document the dogfood self-ship recovery path in the accept reference: on a repo with no configured human, an open review gate is withdrawn with --clear-awaiting-human and the agent's own review under recorded standing authority closes the change

## Where it stands

## Decisions and why

- Kyntrin decided "Implementation review of document-the-self-ship-recovery-path-at-accept": "Aprovar #481" (Claude project thread decision card, 2026-12-17 01:19:19 UTC, answering 'Aprova o review de implementação do #481 (recovery do self-ship no accept.md)?'; relayed by the project coordinator session); recorded by claude-code-trlcg; a relayed claim, not authenticated; ran specsync change review document-the-self-ship-recovery-path-at-accept as Kyntrin with verdict pass

## What was verified

## Open threads

## Timeline

- 2026-12-17T00:56:03Z · start · intent → intent · Document the dogfood self-ship recovery path in the accept reference: on a repo with no configured human, an open review gate is withdrawn with --clear-awaiting-human and the agent's own review under recorded standing authority closes the change ^t-613448
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:56:03Z · advance · intent → design · Intent held by FLOW-16 and the accept reference's standing-authority paragraph; docs only ^t-050b36
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:56:03Z · skip · design → plan · Skill text only; no visuals or interactions ^t-2fc8ac
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:56:30Z · advance · plan → build · native:approved ^t-47e885
  - native_change: document-the-self-ship-recovery-path-at-accept
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:58:04Z · advance · build → test · native:approved ^t-7aaf3f
  - native_change: document-the-self-ship-recovery-path-at-accept
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:58:05Z · advance · test → accept · native:approved ^t-2113eb
  - native_change: document-the-self-ship-recovery-path-at-accept
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:58:05Z · gate-opened · accept → accept · Implementation review of document-the-self-ship-recovery-path-at-accept ^t-e38adc
  - native_change: document-the-self-ship-recovery-path-at-accept
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - holds: accept
  - drives: review
  - by: claude-code (hc trlcg)
- 2026-12-17T01:23:29Z · gate-closed · accept → accept · Implementation review of document-the-self-ship-recovery-path-at-accept ^t-c45be9
  - native_change: document-the-self-ship-recovery-path-at-accept
  - revision: 375685ff0187bfee53246b433cbc854ceab26fe6
  - relayed_by:
    - decided_by: Kyntrin
    - words: Aprovar #481
    - where: Claude project thread decision card, 2026-12-17 01:19:19 UTC, answering 'Aprova o review de implementação do #481 (recovery do self-ship no accept.md)?'; relayed by the project coordinator session
    - recorded_by: claude-code-trlcg
    - native: specsync change review document-the-self-ship-recovery-path-at-accept
    - actor: Kyntrin
  - by: claude-code (hc trlcg)
- 2026-12-17T01:23:30Z · advance · accept → done · native:archived ^t-10030e
  - native_change: document-the-self-ship-recovery-path-at-accept
  - gate: native:archived
  - revision: 375685ff0187bfee53246b433cbc854ceab26fe6
  - by: claude-code (hc trlcg)
