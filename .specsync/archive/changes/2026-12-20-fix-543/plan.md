---
change: fix-543
artifact: plan
---

# Plan

## Approach

Two independent additions to the chough CLI, both reading existing records —
no new persistence.

1. **ID collision check (REQ-cli-087).** In the `change ready` path (and the
   same helper reused by `change new`), parse the change's own
   `.specsync/changes/<id>/deltas/*.md` for new `REQ-<family>-NNN` tokens;
   collect the tokens claimed by every other open change's deltas; read the
   tracked family maximum from `specs/**` and the git-tracked history
   fragments. Refuse on collision or non-increasing allocation, naming the
   conflicting change.
2. **Idempotent close-gate (REQ-cli-088).** In the `checkpoint --close-gate`
   path, when the target gate is already closed with the same identity, exit 0
   with `already closed by <actor> at <time>` instead of erroring; never
   rewrite the existing decision record.

## Steps

1. Add a requirement-ID scanner helper (parse deltas, collect open-change
   claims, tracked family maximum).
2. Wire it into `change ready` (refusal with conflicting change named) and
   `change new` (same check before materializing).
3. Make `checkpoint --close-gate` idempotent for already-closed gates with the
   explicit already-closed-by message.
4. Red-first tests for AC1–AC5, cases bound to the new REQ ids.

## Out of scope

- SpecSync-side reservation service; approval semantics; approvals.json;
  historical renumbering; anything under `.chough/archive/`.

## Risks

- False positives from ids appearing in prose inside deltas → only treat
  tokens in requirement headings/first-table-column positions as claims where
  distinguishable; otherwise accept the small false-positive rate and name the
  conflict so a human can judge.
- Reading the tracked maximum from a large spec tree on every ready → bound
  the scan (specs dir + history fragments), cache per invocation.

## Constraints consulted

- DRIVE-20: route every lifecycle writer through chough subcommands.
- DRIVE-27: record names avoid sequential numbers; requirement IDs keep their
  SpecSync-owned scheme.
- The fabricated-approval guard: idempotent closes never re-record decisions.