---
id: fix-434
state: verifying
type: bug_fix
base_commit: 0af4a3558677be97c447b514f617cdf0820b3564
---

# Fix 434

## Intent

fix 434

## Affected Canonical Specs

- `records`
- `cli`

## Acceptance Criteria

- chough checkpoint --help says --no-native is for a decision that is neither an approval nor a review and names --verdict block for a request for changes at a review gate; REQ-records-008 says the same; the skill's accept closeout no longer offers --no-native for a block at review (red then green in tests/humans.rs)

## No-spec Rationale

Not applicable
