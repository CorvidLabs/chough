---
change: fix-506
artifact: plan
---

# Plan

## Approach

Add the three pieces behind tests written red first, then docs, case file and
changelog fragment.

## Out of scope

- Fix 4 of #506 (`gate-withdrawn`), tracked in #508.
- Moving the stage automatically.

## Steps

1. Failing tests for `--move-gate`, `refused:gate-holds-unstated` and the stage lag.
2. Implement `gate-moved`, `--move-gate`, the refusal and `src/drift.rs`.
3. Docs, skill references, case file, changelog fragment.
4. `fledge run fmt`, `fledge run test`, `fledge run lint`, `chough cases run`,
   `fledge lanes run verify`.

## Risks

- A new Timeline kind is not readable by chough 0.6.7 or older; a session holding a
  `gate-moved` entry needs this release to be read.
- The lag note adds one native status read after `change approve` and `change check`.

## Constraints consulted

- REQ-cli-030: no flag or reason bypasses an open gate; a move keeps the gate open.
- REQ-history-002: the Timeline is append-only; a move appends, never edits.
- #237: a gate that holds a later stage does not refuse an earlier move.
