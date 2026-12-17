---
id: bound-the-relayed-approvals-doctor-finding
state: implementing
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Bound the relayed approvals doctor finding

## Intent

bound the relayed approvals doctor finding

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough doctor's relayed_approvals finding keeps an exact total count but lists at most 10 approvals, open-session approvals first and then archived stories newest first, with an omitted count when the list is cut; a tree with at most 10 relayed approvals lists them all; the finding stays advisory, makes no native read and records nothing.

## No-spec Rationale

Not applicable
