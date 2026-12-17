---
id: scope-doctor-session-sweep-to-the-named-session
state: implementing
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Scope doctor session sweep to the named session

## Intent

scope doctor session sweep to the named session

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- With --session naming an open session or an archived story, chough doctor reports and fixes finished_session and unfinished_archive findings only for that session, leaving other sessions' folders untouched; without --session the sweep is unchanged; a name that is neither an open session nor an archived story is refused and nothing is written.

## No-spec Rationale

Not applicable
