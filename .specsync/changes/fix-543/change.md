---
id: fix-543
state: draft
type: feature
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 543

## Intent

fix 543

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough change ready (or change new) compares a delta's new REQ-cli ids against every other open change's claimed REQ ids and main's max, and refuses or warns naming the conflicting change on collision; checkpoint --close-gate on an already-closed gate exits 0 with an explicit already-closed-by message naming actor and time, so orchestrator batch callers can retry safely

## No-spec Rationale

Not applicable
