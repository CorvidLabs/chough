---
change: fix-543
artifact: design
---

# Design

## Requirement-ID registry (REQ-cli-087)

- **Claim set:** scan every open change `deltas/*.md` except the current one;
  a claim is a `REQ-<family>-NNN` token in an `### REQ-...` heading or a
  requirement table row. Parse per family.
- **Tracked maximum:** highest `REQ-<family>-NNN` in canonical specs
  (`specs/**`) plus git-tracked history fragments; per family.
- **Verdict:** each proposed new ID must be (a) unclaimed by other open
  changes and (b) strictly greater than the tracked maximum. Failure = refuse
  with `requirement id <ID> already claimed by change <other-id>` or
  `requirement id <ID> is not above the tracked maximum <N>`; exit non-zero
  from `change ready` (and the same helper from `change new` before
  materialization).
- No new state file: the registry *is* the open changes' own deltas plus the
  tracked specs — no reservation ledger to keep in sync.

## Idempotent close-gate (REQ-cli-088)

- In the close path, if the gate is already closed: locate the existing
  decision record, print `already closed by <actor> at <time>`, exit 0. The
  record is never rewritten and no new event is appended.
- Still-open gates and mismatched gate IDs keep today's behavior exactly.
- The fabricated-approval guard is untouched: no path here can create a
  decision, only recognize an existing one.

## Data flow

`change ready` → scan own deltas → scan sibling open changes' deltas →
compute tracked maxima → verdict per proposed ID. All reads; failures are
refusals, never silent warnings, because a collision that reaches approval
costs a re-approval.