---
id: fix-584
state: verifying
type: bug_fix
base_commit: 3f1fd90d511562f29aa47f6496c876b604a4a586
---

# Fix 584

## Intent

fix 584

## Affected Canonical Specs

- `cli`
- `history`
- `records`

## Acceptance Criteria

- In a project in a subdirectory of its Git repository, change ship, change check, change ready, gate list, doctor and next decide as they do at the top level, and the regression tests for each fail without the fix.

## No-spec Rationale

Not applicable
