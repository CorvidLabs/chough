---
change: fix-528
artifact: tasks
---

# Tasks

- [x] Red-first tests: five integration tests in `tests/change.rs` and one unit
  test in `src/change.rs` for the restore note, written before the fix and
  confirmed failing (the restore note missing, the tree left staged).
- [x] Implement `CheckSnapshot` (capture, restore) and `restore_note` in
  `src/change.rs`, wired into `write()` for the `check` step only.
- [x] `cargo fmt` and `fledge run fmt` clean; `fledge run lint` clean.
- [x] `cargo test --locked` fully green (all suites, exit 0).
- [x] The delta `deltas/cli.md` adding REQ-cli-084 and the changelog fragment
  `changelog.d/2026-12-19-fix-528.md`.

The change's own native path finishes the work, in this order: `chough change
ready`, the approval, `chough change check fix-528 --commit` materializing
REQ-cli-084, then the commit of source, tests, fragment and `.chough/` records
and the push of `fix/528-refused-check-restores-tree` (no pull request). The
review gate and the ship are a human decision and stop here per the dispatch.
Whether a new HI criterion captures this defect class is the wave owner's call.
