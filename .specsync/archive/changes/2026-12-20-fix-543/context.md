---
change: fix-543
artifact: context
---

# Context

## What led here

2026-12-19's parallel-change wave (six concurrent chough changes + three
spec-sync branches) hit both gaps repeatedly in one day:

1. Three changes each materialized `REQ-cli-083` with different content
   (fix-524, fix-528, fix-526; main's max was 082). Renumbering cost a
   round-trip per branch, and fix-526's renumber landed after approval,
   forcing a full re-approval (SpecSync binds approvals to delta bodies).
2. An orchestrator loop creating sessions and opening/closing scope gates
   across six checkouts silently skipped saves in roughly half of them;
   workers stopped correctly and reported the open gate, but every miss cost
   a round-trip (t26n, t26k, t26g, t26h).

## What a session picking this up mid-flight needs to know

- Allocations in flight at the time of writing: main max REQ-cli-082; open
  branches hold 083 (fix-524), 084 (fix-528), 085 (fix-526), 086 (fix-531).
  This change allocates REQ-cli-087/088.
- `chough checkpoint --close-gate` already returns saved/error; the batch
  caller's gap is distinguishing "saved" from "silently skipped". Idempotency
  with an explicit already-closed message fixes the retry semantics without
  touching approval records.
- The ID comparison must read *open* changes under `.specsync/changes/` only;
  archived changes are history, not claims.
- Related: spec-sync #1190 (prose affected_paths — same friction family),
  spec-sync #1193 (review staleness vs .chough/sessions/).
- DRIVE-27 already moved record *names* away from sequential numbers for this
  exact reason; requirement IDs keep their scheme (SpecSync owns it), so the
  defense here is a collision *check*, not a rename.