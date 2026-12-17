---
change: bound-the-relayed-approvals-doctor-finding
artifact: design
---

# Design

In `src/doctor.rs`, `relayed_approval_findings` collects approvals as before
(open sessions, then archived stories). Archived stories are walked newest first
(story names start with their date, so a reverse name sort). The finding keeps
`count` as the exact total, lists at most `RELAYED_LIST_LIMIT` (10) approvals in that
order, and adds `omitted` (count minus listed) only when the list is cut. Nothing
else changes: the finding stays advisory, has no fix and makes no native read.
