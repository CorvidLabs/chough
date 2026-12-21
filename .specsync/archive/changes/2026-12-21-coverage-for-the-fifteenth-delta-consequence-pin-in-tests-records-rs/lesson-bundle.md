# Lesson bundle: coverage-for-the-fifteenth-delta-consequence-pin-in-tests-records-rs

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Coverage for the fifteenth delta-consequence pin in tests-records-rs
- **Kind**: BugFix
- **Specs**: records
- **Paths**: tests/records.rs
- **Acceptance**: The small_key screenshot pin in tests/records.rs matches the adopted fix-539 reconciliation on this branch; no product or spec text changes ride this coverage change.

## Evidence

- Verification commit: `06dd1d7ef7eb099ef99626fb0c742a3955fb0798`
- Base commit: `eb52849fc22fdad22ec267337d31672e86d4deb3`
- Verified by: `specsync check --spec records`

## From the change's context.md

# Context

The fix-539 archive-evidence PR (this branch) updates `tests/records.rs`'s
`small_key_screenshots_are_committed_beside_the_story` pin to the adopted
reconciled semantics (proposal (a), pi chat 01a289c2 ~08:50 MT via t1x6): the
directory-form archive keeps the screenshot beside its entry under
`.chough/archive/sessions/<id>/evidence/`. The update rode the fix-539 change
locally but the CI audit's meaningful-paths gate requires the changed file to
be covered by an active change on this branch — the fifteenth delta-consequence
pin, disclosed as part of the adopted reconciliation.

Key decision: a no-spec-change coverage change (this one) so the audit gate
passes without touching specs. The full pinned suite is green with the updated
pin (1198/0 after the rebase onto main).

## Key files
- `tests/records.rs` — the updated pin (out of the fix-539 change's declared
  paths, hence this workspace).

## Status
Scope-approved (relayed claim citing Leif's batch answers), verified, archived
on this PR branch.

## From the change's testing.md

# Testing

## Requirement evidence

| Requirement | Evidence |
|-------------|----------|
| REQ-records-017 | Full pinned suite after the rebase onto main: 1198 passed / 0 failed (records target included — `small_key_screenshots_are_committed_beside_the_story` green with the reconciled evidence/ placement). Worker run before push: 1166/0/1; the delta from the rebase is main's merged arcs. |

## Environment

local; pinned 1.89.0 toolchain; `cargo test --locked --no-fail-fast`; no external services.

## Where these lessons go

- `specs/records/context.md`
