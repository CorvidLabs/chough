---
change: no-open-chough-sessions
artifact: plan
---

# Plan

## Approach

A small shell script lists tracked folders under `.chough/sessions/` and fails when there is one. The `Archive` job runs it after the change gate, whatever that gate said, so one run reports both.

## Out of scope

- A Chough command or requirement change.

## Steps

1. Add the script and its test.
2. Wire both into CI and fledge.
3. Update docs/ci.md.

## Risks

This pull request fails its own check until #587 merges.

## Constraints consulted

DRIVE-30.
