---
change: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
artifact: plan
---

# Plan

## Approach

One sentence construction in src/checkpoint.rs changes form; mechanism untouched.

## Steps

1. Locate the Decisions write for gate-driven native approvals.
2. Reword; assert absence of the old form and presence of the marker in a red-first test.
3. Green lane and cases check.

## Out of scope

- REQ-cli-071 mechanism, approvals.json/Timeline shapes, rewriting old sessions.

## Risks

- Low: wording-only; the risk is missing a second construction site — grep for the old form across src/.

## Constraints consulted

REQ-cli-071 (passthrough), DRIVE-20 (relayed gate mechanics), REQ-history-015 (append-only corrections).
