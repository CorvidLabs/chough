---
id: fix-510-test-isolation
state: verifying
type: feature
base_commit: ec22503441e242bb6118c567fb3f561e8aff0ce0
---

# Fix-510-test-isolation

## Intent

fix-510-test-isolation

## Affected Canonical Specs

- None

## Acceptance Criteria

- tests/change.rs and tests/timing.rs isolate XDG_CONFIG_HOME to fixture.root().join(common::USER_CONFIG), unconfigured-actor test uses SYNTHETIC-unconfigured, and cargo fmt/clippy/test pass

## No-spec Rationale

Test-harness isolation only: point XDG_CONFIG_HOME at fixture dir in change and timing tests and use synthetic actor name (#510)
