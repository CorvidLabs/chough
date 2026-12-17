---
id: fix-397
state: implementing
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Fix 397

## Intent

fix 397

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough evidence add --requirement REQ-<module>-<n> records when the module's spec folder spells a hyphen of the ID as an underscore (specs/hash_cache/ for REQ-hash-cache-006); an exact folder name still wins, and an ID no folder resolves is still refused.

## No-spec Rationale

Not applicable
