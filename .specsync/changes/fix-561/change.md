---
id: fix-561
state: verifying
type: documentation
base_commit: 742250018d1737e02c7f746aed4e95dc56e93b69
---

# Fix 561

## Intent

fix 561

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- integrations/templates.toml lists the local template as supported with a new version for its changed description; the integrations README, docs/integrations.md and the template no longer say unqualified until #220; tests/integrations.rs requires every template to be supported (red then green)

## No-spec Rationale

Not applicable
