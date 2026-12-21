---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: requirements
---

# Requirements

## REQ-cli-090 — Relayed approval decisions read as passthrough (chough #544)

As a reviewer auditing session records, I want the Decisions line for a
gate-driven native approval to say what actually happened (the gate close
drove the passthrough as the relayed actor), so the record can never be misread
as an agent running a direct approve in the human's name — the misreading that
cost a High review finding on fix/524.

### Acceptance criteria

1. The passthrough sentence names actor, recorder, and the relayed-claim
   marker; the old `ran specsync change approve ... as <actor>` form is gone
   from new records.
2. --json carries the same wording.
3. Existing recorded sessions stay byte-identical (append-only).

### Out of scope

- Any change to the passthrough mechanism itself (REQ-cli-071/DRIVE-20).
- approvals.json/Timeline record shapes.
