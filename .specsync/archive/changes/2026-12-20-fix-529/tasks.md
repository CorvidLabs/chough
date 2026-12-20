---
change: fix-529
artifact: tasks
---

# Tasks

- [x] Create the change with `chough change new "fix 529" --kind bug-fix --spec cli` and record it as the session's native change.
- [x] Answer the interview (acceptance criteria, public contract, architecture risk, constraints).
- [x] Write the delta modifying REQ-cli-057 at `.specsync/changes/fix-529/deltas/cli.md`.
- [x] Add the red-first tests in `tests/change.rs` and watch them fail before the fix.
- [x] Implement the recording in `src/change.rs` (the folded-in `chough checkpoint --native-change` behavior) and the honest Next: line.
- [x] Add the changelog fragment `changelog.d/2026-12-19-fix-529.md`.
- [x] Run `cargo test --locked`, `fledge run fmt` and `fledge run lint`.

Post-verification, and the steps this run stops before (plain text, not checkboxes):

- The session's scope gate is closed by the human's decision relayed through Chough; this run records no approval.
- `chough change check fix-529` materializes the REQ-cli-057 delta after approval; the requirement text is never hand-edited.
- Review and ship follow the dispatch's STOP point; this branch stops before review and ship.
- Follow-up flagged in the run report, not done here per the dispatch's file scope: the HI criterion CLI-2's parenthetical and `docs/cli.md`'s change-new row still describe the old manual-record Next: line; amend them through HI and a docs change.
