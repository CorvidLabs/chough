---
change: fix-411
artifact: context
---

# Context

#298 and #400 added a pre-ship check to `chough change ship`: it refuses as
`refused:corrupt-history` when any commit from the change's base to HEAD holds any
change other than the shipping one both open and archived, because SpecSync 6.3.0 then
read every archived change as `corrupt-history` and the ship stopped halfway.

SpecSync fixed that in 6.4.2 (CorvidLabs/spec-sync#1104, PR #1114): a change whose
records fail validation decides only its own terminal evidence, and "check, review and
finalize of a third change run as before" (spec-sync's
`tests/integration/terminal_evidence_isolation.rs` at v6.4.4). Chough pins 6.4.4, so
the check now refuses ships that would succeed. A field report on #411 (2026-12-21,
chough 0.6.7, specsync 6.4.3) shows the common case: PR B stacked on PR A, A
squash-merged, main merged into B, so the merge commit holds A both open and archived,
and B's ship is refused although nothing is wrong with B.

The issue says the change that moves the pin has to narrow the check to the shipping
change's own id, or remove it. A change kept both ways is still its own failure in
SpecSync 6.4.4, so the check stays for the shipping change's own id.
