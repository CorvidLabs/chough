---
id: no-open-chough-sessions
state: verifying
type: operations
base_commit: 4c352d6d9bfd95c36bedcb09dbf8504d259c128e
---

# No-open-chough-sessions

## Intent

no-open-chough-sessions

## Affected Canonical Specs

- None

## Acceptance Criteria

- Archive fails on a tip that tracks any file inside a folder under .chough/sessions/, and names each session and the command that finishes it.
- Archive passes when no such folder is tracked.
- The check fails when Git cannot list the files.

## No-spec Rationale

Repository CI only: a script, its test and one job step. No Chough command or requirement changes.
