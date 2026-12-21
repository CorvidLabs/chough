---
id: update-specsync-6-4-4-install-hint-assertions-in-tests
state: verifying
type: operations
base_commit: 187c542c0fcbc9657921e4a29e4d7fec7e72f1b0
---

# Update specsync 6.4.4 install hint assertions in tests

## Intent

Update specsync 6.4.4 install hint assertions in tests

## Affected Canonical Specs

- None

## Acceptance Criteria

- cargo test --test change --test ready passes with specsync@6.4.4 install hint assertions

## No-spec Rationale

Update four hardcoded specsync@6.4.0 install hint test assertions to 6.4.4 to match the pinned SpecSync version.
