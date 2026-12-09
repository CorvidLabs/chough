---
change: fix-442-and-384
artifact: design
---

# Design

No visual change. The readable line is `Approved by <name>, relayed by <recorder>` for a relayed definition approval, and `Approved by <name> (direct)` otherwise. Status JSON adds summary.approval_basis and summary.approval_relayed_by without rewriting the rest of SpecSync's document.
