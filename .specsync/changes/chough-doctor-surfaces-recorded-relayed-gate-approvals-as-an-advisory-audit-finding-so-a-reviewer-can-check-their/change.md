---
id: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
state: verifying
type: feature
base_commit: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
---

# Chough doctor surfaces recorded relayed gate approvals as an advisory audit finding so a reviewer can check their citations

## Intent

chough doctor surfaces recorded relayed gate approvals as an advisory audit finding so a reviewer can check their citations

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough doctor reports an advisory relayed_approvals finding when a tree has gate approvals recorded as relayed claims: it counts them and names each approval's session and gate so a reviewer can check the citation. The finding is advisory and never makes chough doctor exit 1. Doctor records no human decision and makes no native read for it. A tree with no relayed approvals shows no relayed_approvals finding.

## No-spec Rationale

Not applicable
