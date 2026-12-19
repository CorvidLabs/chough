---
id: fix-530-and-532
state: verifying
type: bug_fix
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 530 and 532

## Intent

fix 530 and 532

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- Passed-through native hints that name wrapped specsync steps (check, ship, new) are annotated on stderr with the chough commands, including on a refused check; the fork advisory prints only on the first successful plan->build of a session; ship-status is never mislabeled as ship; stdout stays SpecSync's bytes.

## No-spec Rationale

Not applicable
