---
id: fix-411
state: verifying
type: bug_fix
base_commit: 0af4a3558677be97c447b514f617cdf0820b3564
---

# Fix 411

## Intent

fix 411

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- change ship refuses as refused:corrupt-history only when a commit between the change's base and HEAD holds the shipping change's own id both open and archived; a commit holding another change both ways, as a stacked branch that merged main after its base was squash-merged leaves, no longer stops the ship, which runs specsync change ship; the shallow-clone, unreadable-commit and unreadable-tree refusals and the whole-range check are kept (red then green in tests/change.rs)

## No-spec Rationale

Not applicable
