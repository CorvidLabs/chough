---
id: fix-528
state: verifying
type: feature
base_commit: 26da0a7811c37e471dc0c35dbab2a8f0984d2af6
---

# Fix 528

## Intent

fix 528

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- A refused chough change check (its materialize commit rejected by a pre-commit hook) leaves git status --porcelain empty and the change's state.json at its pre-check bytes (draft, canonical_applied false); the half-written materialized spec, history fragment and records are unstaged and reverted or removed; the agent's own uncommitted edit and untracked files survive byte for byte with the index as before; a check that commits, a check that wrote nothing and a check outside Git pass through exactly as before; the failed run keeps SpecSync's output and exit code and adds one stderr line naming the reverted paths and the chough change check command to run again. Pinned by five integration tests in tests/change.rs and one unit test in src/change.rs; cargo test --locked, fledge run fmt and fledge run lint exit 0.

## No-spec Rationale

Not applicable
