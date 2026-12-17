---
id: fix-474
state: implementing
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Fix 474

## Intent

fix 474

## Affected Canonical Specs

- `cli`
- `history`

## Acceptance Criteria

- With several unfinished open sessions and no pointer, a command that needs a session refuses with exit 1 naming chough session use <id>, chough session new <key> and chough session close <id> --reason <why>; it lists at most five session IDs and, past five, the count of the rest and chough session list.

## No-spec Rationale

Not applicable
