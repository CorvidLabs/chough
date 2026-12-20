# Lesson bundle: fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-544: relayed approval decisions read as passthrough not direct approve
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/checkpoint.rs, tests/checkpoint.rs
- **Acceptance**: The Decisions line for a relayed approval whose gate close drove the native approve describes the passthrough (native approval driven by the gate close as <actor>, relayed: human words quoted above, recorded by <recorder>) and never reads as a direct approve run by an agent in the human's name; a relayed-claim-not-authenticated marker note sits adjacent; --json output carries the same wording; prior recorded sessions are not rewritten (append-only records untouched)

## Evidence

- Verification commit: `392d30a3ad1bdc0d3f58c7e41a5c6144014b213e`
- Base commit: `5ce441e3a6c467b993f4edd043e0f9a2690ce300`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Source issue: chough #544, found reviewing fix/524 (reviewer flagged High; the
record itself was legitimate). The passthrough is correct per DRIVE-20/REQ-cli-071;
only the Decisions sentence misleads. Implementation lives in src/checkpoint.rs
where the native step writes into the session's Decisions and why. Grep for the
old form across src/ to catch any second construction site. This change is in
the approval-recording lane: draft-first, scope gate routed through the top
coordinator, and the wording ships only with Leif's explicit scope approval.

## From the change's testing.md

# Testing

| Case | Target | Evidence |
|------|--------|----------|
| TC-cli-relayed-approval-decision-passthrough-wording | tests/checkpoint.rs | pending |

Red-first required before implementation.

## Where these lessons go

- `specs/cli/cli.3md`
