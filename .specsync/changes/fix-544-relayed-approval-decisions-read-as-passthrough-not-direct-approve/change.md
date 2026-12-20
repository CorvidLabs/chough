---
id: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve
state: verifying
type: feature
base_commit: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
---

# Fix-544: relayed approval decisions read as passthrough not direct approve

## Intent

fix-544: relayed approval decisions read as passthrough not direct approve

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- The Decisions line for a relayed approval whose gate close drove the native approve describes the passthrough (native approval driven by the gate close as <actor>, relayed: human words quoted above, recorded by <recorder>) and never reads as a direct approve run by an agent in the human's name; a relayed-claim-not-authenticated marker note sits adjacent; --json output carries the same wording; prior recorded sessions are not rewritten (append-only records untouched)

## No-spec Rationale

Not applicable
