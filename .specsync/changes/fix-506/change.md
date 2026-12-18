---
id: fix-506
state: implementing
type: bug_fix
base_commit: 1d0f3179ddf15ac24b9fd1218ad44e7630109c3e
---

# Fix 506

## Intent

fix 506

## Affected Canonical Specs

- `cli`
- `history`
- `reporting`

## Acceptance Criteria

- A session whose native change is approved, implementing or verifying while its stage lags behind is told so by chough change approve, chough change check and chough next, naming the stage advance or the gate to move; checkpoint --awaiting-human with --drives approve or review refuses without --holds when the current stage is not plan or accept respectively; checkpoint --move-gate re-homes an open gate to another stage and native step without closing it, logged as a gate-moved Timeline entry; the issue's repro gets out with --move-gate and stage advance and no withdrawal

## No-spec Rationale

Not applicable
