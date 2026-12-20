---
id: fix-543
state: verifying
type: feature
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 543

## Intent

fix 543

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough change ready (or change new) refuses — never silently warns — when a delta's new REQ-cli id is claimed by another open change or is not strictly greater than the tracked family maximum, naming the conflicting change and the colliding id; checkpoint --close-gate on an already-closed gate exits 0 with an explicit already-closed-by message naming the original actor and time, saving nothing; REQ-cli-050 is modified so refused:gate-not-open applies only when no open or already-closed gate has the text

## No-spec Rationale

Not applicable
