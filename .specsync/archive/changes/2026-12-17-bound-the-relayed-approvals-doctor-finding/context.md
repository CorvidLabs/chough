---
change: bound-the-relayed-approvals-doctor-finding
artifact: context
---

# Context

On a branch with an open session, `chough doctor` lists every relayed approval in the
tree. In this repository that is about 400 archived approvals, about 73 KB of JSON
(measured at 091fe723 with one open session), which buries every other finding and
makes `doctor` and `doctor --fix` output hard to read for agents with small context.
The count is useful; the full list rarely is, and a reviewer can grep the records for
the marker when they need all of them.
