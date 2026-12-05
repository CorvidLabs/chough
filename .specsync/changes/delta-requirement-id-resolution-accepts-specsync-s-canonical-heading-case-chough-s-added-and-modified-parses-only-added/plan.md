---
change: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added
artifact: plan
---

# Plan

## Approach

One match arm change + tests for both spellings.

## Out of scope

- Any specsync-side change (its parser already accepts both).

## Steps

1. Patch added_and_modified.
2. Unit tests: canonical case, legacy case, mixed.
3. cargo test; the live tob scenario re-checked.

## Risks

- None: broadens acceptance only.

## Constraints Consulted

- docs/HLD.md:882 canonical delta format; live failure in tob REQ-core-50.
