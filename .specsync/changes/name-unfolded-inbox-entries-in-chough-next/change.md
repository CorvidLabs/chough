---
id: name-unfolded-inbox-entries-in-chough-next
state: verifying
type: bug_fix
base_commit: ee8d259579e38257fd14738382061f49a54fa0ca
---

# Name unfolded inbox entries in chough next

## Intent

Name unfolded inbox entries in chough next

## Affected Canonical Specs

- `cli`
- `history`

## Acceptance Criteria

- With unfolded inbox entries, chough next text names the count, the sender, and chough inbox fold, and Open questions stays none until fold. With an empty inbox, next prints no Inbox line.

## No-spec Rationale

Open threads still come from a folded question. This only adds the unfolded count and senders to the next view.
