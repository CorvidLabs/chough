---
id: document-the-self-ship-recovery-path-at-accept
state: implementing
type: documentation
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Document the self-ship recovery path at accept

## Intent

document the self-ship recovery path at accept

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- The accept reference (canonical and .agents copy, identical) names the recovery for a repo with no configured human and an open review gate: --close-gate refuses there, so the agent withdraws the gate with --clear-awaiting-human, records its own review only under a recorded standing authority, ships, and moves to done with stage advance --reason; the 0.6.5 accept.md digest is known-outdated so installed copies update, and the skill-release fixture pins the new current bundle.

## No-spec Rationale

Workflow skill guidance only; no CLI contract changes
