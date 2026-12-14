---
id: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
state: verifying
type: bug_fix
base_commit: cea123b9286ff5db3b2390061c76f34f3263797e
---

# Chough's own output teaches the lifecycle: stage-aware Run lines, passthrough stderr next lines, wrapper-naming ready fix lines, and a missing-delta finding

## Intent

chough's own output teaches the lifecycle: stage-aware Run lines, passthrough stderr next lines, wrapper-naming ready fix lines, and a missing-delta finding

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- AC1: chough next prints a stage-aware Run: line at intent (criteria referenced), design, and build for a change-carrying session with no open gate. AC2: chough change new and chough change answer print one stderr Next: line on exit 0 (stdout JSON unchanged) pointing at checkpoint --native-change / chough change answer / chough change ready and naming the human-decision wrapper. AC3: ready's fix lines for raw specsync answer/approve name the chough wrapper for human decisions and the agent's own actor for self-driven runs; a missing delta file is reported with its exact path and heading grammar. AC4: no chough-owned output recommends raw specsync change new or raw specsync change status/check where chough wrappers exist.

## No-spec Rationale

Not applicable
