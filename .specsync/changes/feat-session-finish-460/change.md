---
id: feat-session-finish-460
state: verifying
type: feature
base_commit: 7ead80cff74cd318dc9343759089c186de41e5af
---

# Feat-session-finish-460

## Intent

feat-session-finish-460

## Affected Canonical Specs

- `history`
- `cli`

## Acceptance Criteria

- chough session finish archives a stranded session, records the stages it never walked, withdraws its open gates, and all targeted tests, fmt, clippy, and chough doctor pass.

## No-spec Rationale

Implements session finish command to archive stranded sessions and withdraw open gates (#460); no canonical spec changes required.
