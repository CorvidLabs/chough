---
id: hi-1-0-0-pin
state: verifying
type: operations
base_commit: d15296996917fd65dab6240910ab29665aeb37f2
---

# Hi 1.0.0 pin

## Intent

hi 1.0.0 pin

## Affected Canonical Specs

- None

## Acceptance Criteria

- Every hi pin (CI installs, README, AGENTS.md, docs/ci.md, docs/integrations.md, the SpecSync config header) names 1.0.0 and tests/package.rs's pin agreement test passes; hi/AGENTS.md is the hi 1.0 seed; fledge lanes run verify passes with hi 1.0.0 on PATH, and hosted CI passes

## No-spec Rationale

Toolchain pin only: REQ-cli-019 requires README, AGENTS.md, CI, the docs and the SpecSync config header to agree on the pinned hi version without naming it, so moving every pin from 0.8.0 to 1.0.0 together changes no requirement.
