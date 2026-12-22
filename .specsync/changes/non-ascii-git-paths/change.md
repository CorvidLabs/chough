---
id: non-ascii-git-paths
state: verifying
type: bug_fix
base_commit: b67577051a54decb454618674819768c9aa6d931
---

# Non ascii git paths

## Intent

non ascii git paths

## Affected Canonical Specs

- `cli`
- `history`

## Acceptance Criteria

- A gate summary, the evidence snapshot and the pending archive check read a file name as it is on disk, and the regression test for each fails without the fix

## No-spec Rationale

Not applicable
