---
change: fix-528
artifact: plan
---

# Plan

## Approach

Capture the pre-check git state in Chough's `write()` wrapper for the `check`
step, before SpecSync runs: the repository top level, `git status
--porcelain=v1 -z -uall --no-renames` (path -> XY state), the worktree bytes of
every dirty path, and the `.git/index` file's bytes. When `specsync change
check` exits non-zero and the after-state differs from the snapshot, restore:
write the index's pre-step bytes back, then per path - dirty before: its
captured bytes back (or removed, if it was deleted before); clean and tracked
before: `git restore --source=HEAD --worktree`; absent before: removed (a file
SpecSync created). One stderr line after SpecSync's output names the restored
paths and the `chough change check` command to run again; a restore that cannot
finish says so and names `git status`.

## Out of scope

- SpecSync itself: the half-written state is SpecSync's write order; Chough
  only undoes it. No SpecSync change is proposed here.
- `chough change ship`'s own native steps and the review gate: the dispatch
  stops before review/ship.
- Repairing a tree already stuck from a pre-fix run: the restore is faithful to
  the pre-check state, so a change already left at `verifying` by chough 0.6.7
  stays as it is until the agent or SpecSync moves it.
- Gitignored files SpecSync writes (`.specsync/hashes.json`,
  `.specsync/change.lock`): they are not part of the tree or index and are
  regenerated locally.
- A new HI criterion for this defect class: none exists; FLOW-14 is cited as
  the closest principle, and capturing a new one is the wave owner's call.

## Steps

1. Red-first tests in `tests/change.rs`: a stub `specsync` that materializes
   with the EOF blank line and a real pre-commit hook that refuses it; the
   refused check restores tree and index; the agent's own dirty edit and
   untracked file survive; a committing check is left alone; a failing check
   that wrote nothing and a check outside Git pass through untouched.
2. Implement `CheckSnapshot` capture and restore plus the note in
   `src/change.rs`, wired into `write()` for the `check` step only.
3. `cargo fmt`, `fledge run fmt`, `fledge run lint`, `cargo test --locked`.
4. Run the full lifecycle honestly on this branch: `chough change new "fix 528"`,
   answers, artifacts, this delta, `chough change ready`, approval, and
   `chough change check fix-528 --commit` materializing REQ-cli-084.
5. Changelog fragment `changelog.d/2026-12-19-fix-528.md`; commit source,
   tests, the fragment and `.chough/` records on `fix/528-refused-check-restores-tree`.

## Risks

- A restore could clobber the agent's own work: avoided by restoring captured
  pre-step bytes for dirty paths and HEAD bytes only for paths that were clean,
  pinned by `a_refused_check_keeps_the_agents_own_uncommitted_work`.
- A restore could run when nothing was written and mask a plain SpecSync
  refusal: the note and any restore happen only when the after-state differs
  from the snapshot; a no-write failure passes through byte for byte, pinned by
  `a_failed_check_that_wrote_nothing_passes_through_untouched`.
- Non-UTF-8 paths or a missing repository: capture returns `None` and the step
  passes through exactly as before, pinned by
  `a_refused_check_outside_git_passes_through`.
- The index restore overwrites a concurrent git process's work: the snapshot and
  restore happen inside one `chough change check` run, with no other git writer
  in the window; a `git status` refresh of the index's stat cache is
  content-identical.

## Constraints consulted

- REQ-cli-057: `chough change check` passes SpecSync's stdout, stderr and exit
  code through unchanged; the restore note is one stderr line after them, the
  shape REQ-cli-081's `Stage lag:` line already set.
- FLOW-14: nothing partial is recorded - extended here from a stopped run to a
  refused one.
- DRIVE-20: agents move a change through Chough only, so a refused check must
  stay retryable through `chough change check`.
- Repo rule: never edit requirement text in `specs/*/requirements.md` by hand;
  SpecSync materializes the approved delta at check time.
