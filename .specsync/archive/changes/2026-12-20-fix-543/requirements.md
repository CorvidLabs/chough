---
change: fix-543
artifact: requirements
---

# Requirements

## Why

Three concurrent chough changes on 2026-12-19 each independently materialized
`REQ-cli-083` with different content (fix-524, fix-528, fix-526); main's highest
was 082. The collision surfaced only when branches met, and one renumber landed
after approval, forcing a full re-approval because SpecSync binds approvals to
delta bodies. Separately, an orchestrator loop closing scope gates across six
checkouts silently skipped saves in roughly half of them; every affected worker
correctly stopped and reported rather than self-recording, but each miss cost a
round-trip. (Issue #543.)

## Acceptance criteria (observable outcomes)

- AC1: With a second open change claiming `REQ-cli-NNN`, `chough change ready`
  on a change whose delta proposes the same ID exits non-zero and names the
  conflicting change and the colliding ID.
- AC2: A delta proposing an ID at or below the tracked family maximum (read
  from canonical specs and history fragments) is refused with the maximum named.
- AC3: A delta whose new IDs are unique among open changes and above the
  tracked maximum passes ready unchanged.
- AC4: `chough checkpoint --close-gate` on an already-closed gate exits 0,
  prints `already closed by <actor> at <time>`, and does not modify the record.
- AC5: A still-open gate closes exactly as today; a mismatched gate ID still
  errors.

## Out of scope

- Any SpecSync-side reservation service (that is spec-sync #1190's sibling
  discussion; the SpecSync-side equivalent stays open).
- Changing approval semantics, approvals.json, or the fabricated-approval guard.
- Renumbering helpers or migrations for historical collisions.