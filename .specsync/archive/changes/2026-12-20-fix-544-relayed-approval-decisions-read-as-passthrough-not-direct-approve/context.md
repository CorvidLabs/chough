---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: context
---

# Context

Source issue: chough #544, found reviewing fix/524 (reviewer flagged High; the
record itself was legitimate). The passthrough is correct per DRIVE-20/REQ-cli-071;
only the Decisions sentence misleads. Implementation lives in src/checkpoint.rs
where the native step writes into the session's Decisions and why. Grep for the
old form across src/ to catch any second construction site. This change is in
the approval-recording lane: draft-first, scope gate routed through the top
coordinator, and the wording ships only with Leif's explicit scope approval.
