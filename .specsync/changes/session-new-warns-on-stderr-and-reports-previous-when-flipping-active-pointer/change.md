---
id: session-new-warns-on-stderr-and-reports-previous-when-flipping-active-pointer
state: verifying
type: bug_fix
base_commit: cd7447192989a3c98c48f2e87825f171c8da8aaf
---

# Session new warns on stderr and reports previous when flipping active pointer

## Intent

session new warns on stderr and reports previous when flipping active pointer

## Affected Canonical Specs

- `history`

## Acceptance Criteria

- When an open session is already active, chough session new prints a stderr warning naming the old and new session IDs and --session/CHOUGH_SESSION, and includes previous in its JSON output; when no open session was active, it emits no warning and omits previous.

## No-spec Rationale

Not applicable
