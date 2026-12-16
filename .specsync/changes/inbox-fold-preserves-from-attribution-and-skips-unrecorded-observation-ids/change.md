---
id: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
state: verifying
type: bug_fix
base_commit: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
---

# Inbox fold preserves from-attribution and skips unrecorded observation ids

## Intent

inbox fold preserves from-attribution and skips unrecorded observation ids

## Affected Canonical Specs

- `history`

## Acceptance Criteria

- inbox fold stores from <name>: <text> for decision, completed, and question entries; skips observation entries whose ID has no backing evidence record (leaving them unfolded, not promoting them into session.observations, warning on stderr, and naming them in JSON skipped); folds recorded observations normally.

## No-spec Rationale

Not applicable
