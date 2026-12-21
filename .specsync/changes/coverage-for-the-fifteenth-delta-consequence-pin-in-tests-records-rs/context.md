---
change: coverage-for-the-fifteenth-delta-consequence-pin-in-tests-records-rs
artifact: context
---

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
