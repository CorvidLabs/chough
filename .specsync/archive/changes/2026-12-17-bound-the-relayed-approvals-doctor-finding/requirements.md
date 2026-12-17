---
change: bound-the-relayed-approvals-doctor-finding
artifact: requirements
---

# Requirements

Modifies `REQ-cli-075` in `specs/cli/requirements.md` via `deltas/cli.md`: the
`relayed_approvals` finding keeps its exact `count` and lists at most 10 approvals,
open sessions first, then archived stories newest first, with `omitted` when cut.
