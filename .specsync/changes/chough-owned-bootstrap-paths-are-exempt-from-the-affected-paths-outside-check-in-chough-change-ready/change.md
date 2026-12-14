---
id: chough-owned-bootstrap-paths-are-exempt-from-the-affected-paths-outside-check-in-chough-change-ready
state: verifying
type: bug_fix
base_commit: cea123b9286ff5db3b2390061c76f34f3263797e
---

# Chough-owned bootstrap paths are exempt from the affected-paths outside check in chough change ready

## Intent

chough-owned bootstrap paths are exempt from the affected-paths outside check in chough change ready

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- AC1: on a freshly chough-init'd repo, chough change ready does not report chough's own bootstrap files (.agents skill tree, .chough records incl. sessions/archive/README, .specsync baseline files, hi/ files, INTENT.md, knowledge/ scaffolding, .gitattributes) as outside the declared paths, whether untracked or newly tracked since the change base. AC2: genuinely undeclared product paths are still reported, and the fix line stays correct and complete. AC3: pinned by red-first tests in the repo's test suite.

## No-spec Rationale

Not applicable
