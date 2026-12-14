---
kind: bug
id: 2026-12-13-relayed-gate-approvals-are-unauthenticated-and-never-audited
aliases: []
title: relayed gate approvals are unauthenticated and never audited
status: wont-fix
classification: unclassified
scope: in-scope
impact: "High for the adoption goal: agents sharing one repo means a single injected or buggy agent can manufacture a human approval and close the gate standing between a change and merge or release; the ledger would show a plausible configured-human approval with a fabricated citation."
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
fixture: any chough repo with one [[human]] configured in .chough/local/identity.toml and one open gate
environment: design (platform independent)
revision: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
found_by: unknown agent (hc t1vk) (manual report)
session: 2026-12-13-audit-team-adoption
actor:
  - terminal: t1vk
related: []
created: 2026-12-13T17:44:37Z
updated: 2026-12-14T01:00:11Z
---
# relayed gate approvals are unauthenticated and never audited

**What happened:** Any agent can close an open human gate with a relay attributed to a configured human and arbitrary --words/--where/--recorded-by; chough records it as a relayed claim, not authenticated, and chough doctor has no approval-integrity check.

Actual: decided-by must resolve to exactly one configured human (src/humans.rs resolve; refuses unknown or ambiguous, no fallback to an agent account) — a real control. But the claim is trust-based by design: src/checkpoint.rs check_relay only checks open-gate, four non-blank flags, configured human, and length, and RELAY_PROVENANCE states it records who is said to have decided, not proof. --where is never resolved to a real message because chough has no access to chat, and chough doctor audits none of it (no check for a gate opened and closed by the same recorded-by agent, an unparseable citation, or a native-driving gate closed with --no-native).

**Steps:** Trigger: chough gate record --gates <N> --decided-by <configured-human> --words approve --where <any-string> --recorded-by <agent> on an open gate, or chough checkpoint --close-gate equivalently; an agent can also open a gate with --awaiting-human and close it with a fabricated relay in the same breath.
1. open a gate: chough checkpoint --awaiting-human g
2. close it: chough gate record (or checkpoint --close-gate) with --decided-by of a configured human and arbitrary --words/--where
3. observe the decision recorded under the display name of the configured human as a relayed claim, and chough doctor reporting nothing

**Expected:** The invariant that approvals come from a human is unbendable: a fabricated approval is prevented structurally or detected and audited so a reviewer can void it on sight.

**Why it matters:** High for the adoption goal: agents sharing one repo means a single injected or buggy agent can manufacture a human approval and close the gate standing between a change and merge or release; the ledger would show a plausible configured-human approval with a fabricated citation.

**Fix:** Not fixed yet.

## Log

- 2026-12-13T17:44:37Z · Reported (manual report) · by unknown agent (hc t1vk)
- 2026-12-13T18:23:56Z · Verification (2026-12-13, team-adoption audit): reproduced end-to-end in a throwaway temp repo with a synthetic Demo Human. Opened a gate, then closed it with chough checkpoint --close-gate using --decided-by demo, --words approve, a --where citation that resolves to nothing, and --recorded-by rogue-agent. Chough recorded the decision attributing the approval to the configured human with no refusal, and chough doctor reported zero findings on it. Confirms relayed approvals are unauthenticated and unaudited. · by unknown agent (hc t1vk)
- 2026-12-14T01:00:11Z · status: open -> wont-fix. Outcome: fixed and shipped as PR #462 (merged 2b6bb885) - recorded relayed gate approvals now surface as an advisory doctor finding so a reviewer can check their citations (REQ-cli-075, FLOW-16). The original finding's ask is satisfied; wont-fix as a standalone open bug because the product change landed. Checked by the GLM orchestrator seat 2026-12-14 via gh pr view 462 and the merged doctor code. · by unknown agent (hc t1t7)
