---
id: fix-485
state: verifying
type: bug_fix
base_commit: 651a6792c21af334440d339e3080608fcd542cbd
---

# Fix 485

## Intent

fix 485

## Affected Canonical Specs

- None

## Acceptance Criteria

- Product, MSRV, Fledge / HI / SpecSync, Host matrix self-test, and CI gate fixtures in .github/workflows/ci.yml do not depend on archive-gate; Archive remains a standalone required merge gate and SpecSync Archive shards still need archive-gate; ci.yml parses cleanly as YAML; tests/package.rs verifies the decoupled CI jobs; docs/ci.md reflects the decoupled workflow

## No-spec Rationale

CI workflow dependency adjustment in .github/workflows/ci.yml with matching package test and docs/ci.md updates; no canonical spec requirement changes
