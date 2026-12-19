---
change: fix-528
artifact: testing
---

# Testing

Red first: the five integration tests were written before the fix and run
against unmodified `src/change.rs`; the two restore tests failed for the right
reason (no restore note, tree left staged), the three guard tests passed,
pinning the unchanged pass-through behavior.

After the fix, all run against the real `chough` binary with a stub `specsync`
on PATH and real git repositories:

- `a_refused_materialize_commit_restores_the_tree_and_the_index`: a real
  pre-commit hook (`git diff --cached --check`) refuses the stub's materialize
  commit; chough exits 1, SpecSync's `new blank line at EOF` passes through,
  `git status --porcelain` is empty afterwards, `state.json` holds its
  pre-check bytes, the requirement text is reverted, and the history fragment
  and verification records are gone.
- `a_refused_check_keeps_the_agents_own_uncommitted_work`: an uncommitted edit
  and an untracked file predate the check and survive byte for byte, unstaged
  and untracked as before.
- `a_committed_check_is_left_alone`: without the hook the same stub commits;
  chough exits 0, the materialize commit stands, no restore note.
- `a_failed_check_that_wrote_nothing_passes_through_untouched`: stderr is
  SpecSync's bytes exactly, nothing touched.
- `a_refused_check_outside_git_passes_through`: no repository, no restore,
  refusal passes through.
- `a_restore_note_names_the_cause_source_and_the_command_to_run_again` (unit):
  the note's shape for `--commit`, `--no-commit` and a failed restore.

Checks run, with real exit codes: `cargo test --locked` (all suites, exit 0),
`fledge run fmt` (exit 0 after `cargo fmt`), `fledge run lint` (exit 0). The
lifecycle run at the end (`chough change check fix-528 --commit` with the real
SpecSync) is the end-to-end check that the materialize path still commits.
## Requirement evidence

| Requirement | Test |
|---|---|
| REQ-cli-083 | AC1: `tests/change.rs` a_refused_materialize_commit_restores_the_tree_and_the_index (a real pre-commit hook refuses the stub's materialize commit; chough exits 1, SpecSync's `new blank line at EOF` passes through, `git status --porcelain` is empty afterwards, `state.json` holds its pre-check bytes, the requirement text is reverted, the history fragment and verification records are gone); AC2: `tests/change.rs` a_refused_check_keeps_the_agents_own_uncommitted_work (an uncommitted edit and an untracked file survive byte for byte, unstaged and untracked as before) and the `src/change.rs` unit test a_restore_note_names_the_cause_source_and_the_command_to_run_again (the note names `chough change check <id>` and its `--no-commit` shape); AC3: `tests/change.rs` a_committed_check_is_left_alone, a_failed_check_that_wrote_nothing_passes_through_untouched and a_refused_check_outside_git_passes_through. Run with `cargo test --locked` (exit 0) and the tests red first against unmodified `src/change.rs` (exit 101). |
