---
id: dependency-advisories
state: verifying
type: bug_fix
base_commit: 426940244aabf3481e3c8846cf9165ba888505de
---

# Dependency advisories

## Intent

dependency advisories

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- cargo audit --deny yanked passes with only the documented exception, the release check runs it, and all tests pass

## No-spec Rationale

A lock file update and one more step in the release task; no contract or behavior of the chough command changes
