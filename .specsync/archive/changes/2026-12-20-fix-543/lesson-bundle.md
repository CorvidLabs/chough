# Lesson bundle: fix-543

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 543
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/ready.rs, src/change.rs, src/checkpoint.rs, tests/, .chough/cases/, specs/cli/requirements.md, specs/cli/cli.spec.md, changelog.d/
- **Acceptance**: chough change ready (or change new) refuses — never silently warns — when a delta's new REQ-cli id is claimed by another open change or is not strictly greater than the tracked family maximum, naming the conflicting change and the colliding id; checkpoint --close-gate on an already-closed gate exits 0 with an explicit already-closed-by message naming the original actor and time, saving nothing; REQ-cli-050 is modified so refused:gate-not-open applies only when no open or already-closed gate has the text

## Evidence

- Verification commit: `fe64410c73aacbf12d0cced94c3a91a2c99b2419`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli --spec history --spec records --spec reporting`

## From the change's context.md

# Context

## What led here

2026-12-19's parallel-change wave (six concurrent chough changes + three
spec-sync branches) hit both gaps repeatedly in one day:

1. Three changes each materialized `REQ-cli-083` with different content
   (fix-524, fix-528, fix-526; main's max was 082). Renumbering cost a
   round-trip per branch, and fix-526's renumber landed after approval,
   forcing a full re-approval (SpecSync binds approvals to delta bodies).
2. An orchestrator loop creating sessions and opening/closing scope gates
   across six checkouts silently skipped saves in roughly half of them;
   workers stopped correctly and reported the open gate, but every miss cost
   a round-trip (t26n, t26k, t26g, t26h).

## What a session picking this up mid-flight needs to know

- Allocations in flight at the time of writing: main max REQ-cli-082; open
  branches hold 083 (fix-524), 084 (fix-528), 085 (fix-526), 086 (fix-531).
  This change allocates REQ-cli-087/088.
- `chough checkpoint --close-gate` already returns saved/error; the batch
  caller's gap is distinguishing "saved" from "silently skipped". Idempotency
  with an explicit already-closed message fixes the retry semantics without
  touching approval records.
- The ID comparison must read *open* changes under `.specsync/changes/` only;
  archived changes are history, not claims.
- Related: spec-sync #1190 (prose affected_paths — same friction family),
  spec-sync #1193 (review staleness vs .chough/sessions/).
- DRIVE-27 already moved record *names* away from sequential numbers for this
  exact reason; requirement IDs keep their scheme (SpecSync owns it), so the
  defense here is a collision *check*, not a rename.

## From the change's design.md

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

## From the change's testing.md

# Testing

## Evidence per requirement

| Requirement | Evidence (commit / run) | Result |
|---|---|---|
| REQ-cli-087 | failing-first test + green run on the fix commit | pending |
| REQ-cli-088 | failing-first test + green run on the fix commit | pending |

## Verification commands

- `cargo test --locked`
- `specsync check --spec cli --spec history --spec records --spec reporting`
- `chough cases check`

## Case-to-requirement binding

TC-cli-close-gate-idempotent links REQ-cli-050 (canonical, governs
checkpoint --close-gate; this change modifies it). TC-cli-req-id-registry-collision
links REQ-cli-067 while fix-543 is draft; after scope approval, once native
state reaches implementing/verifying, it re-binds to REQ-cli-087 (cases check
resolves native-change-added ids from approved state onward).

## Scenarios

1. Two open changes claiming the same new REQ id: ready on the second refuses
   and names the first (AC1).
2. Delta proposing an id equal to or below the tracked family maximum: refused
   with the maximum named (AC2).
3. Delta with unique, above-maximum ids: ready passes (AC3).
4. `checkpoint --close-gate` twice on the same gate: second close exits 0 with
   the already-closed-by line; record unchanged (AC4).
5. `checkpoint --close-gate` on a still-open gate closes it as today; a
   mismatched gate id still errors (AC5).

## Where these lessons go

- `specs/cli/cli.3md`
