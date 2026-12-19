# Lesson bundle: fix-528

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 528
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/change.rs, tests/change.rs, changelog.d/2026-12-19-fix-528.md
- **Acceptance**: A refused chough change check (its materialize commit rejected by a pre-commit hook) leaves git status --porcelain empty and the change's state.json at its pre-check bytes (draft, canonical_applied false); the half-written materialized spec, history fragment and records are unstaged and reverted or removed; the agent's own uncommitted edit and untracked files survive byte for byte with the index as before; a check that commits, a check that wrote nothing and a check outside Git pass through exactly as before; the failed run keeps SpecSync's output and exit code and adds one stderr line naming the reverted paths and the chough change check command to run again. Pinned by five integration tests in tests/change.rs and one unit test in src/change.rs; cargo test --locked, fledge run fmt and fledge run lint exit 0.

## Evidence

- Verification commit: `3463f44d3452fda8cfd8a0b0c4199673ec1bc028`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

chough #528 (Jackdaw process audit, wave 1): when `chough change check <id>` fails
after SpecSync has started writing - for example a pre-commit hook rejects the
materialize commit - the tree is left half-written: the materialized spec, its
history fragment and the change's records stay staged, `state.json` says
`verifying` with `canonical_applied: true`, and nothing is committed. Rerunning
fails the same way, so the agent is stuck. Reproduced on chough 0.6.7 at main
9f16614 with SpecSync 6.4.0 (issue text, steps 1-4).

Expected, per the issue: a refused check leaves the working tree and index
exactly as they were (the attempt log aside, if SpecSync wants to keep it), and
the error names the cause and the next command.

What a session picking this up needs to know:

- The fix lives in Chough's wrapper (`src/change.rs` `write()`), not in
  SpecSync: Chough captures the pre-check git state, and on a non-zero exit
  with detected writes it restores the index and worktree.
- The pass-through invariant (REQ-cli-057) holds: stdout, SpecSync's stderr and
  the exit code are unchanged; the restore note is one extra stderr line after
  them, the same shape as the existing `Stage lag:` line (REQ-cli-081).
- No prior attempt; the restore is byte-faithful, so `state.json` returns to
  exactly its pre-check bytes (draft + `canonical_applied: false` for a change
  that was draft), not to a guessed state.
- Leif's batch scope approval for this wave is quoted in the session objective;
  the dispatch's scope gate is recorded there. No existing HI criterion covers
  this defect class exactly; FLOW-14 ("nothing partial is recorded") is the
  closest existing principle and is the trace of the new requirement.

## From the change's testing.md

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
| REQ-cli-084 | AC1: `tests/change.rs` a_refused_materialize_commit_restores_the_tree_and_the_index (a real pre-commit hook refuses the stub's materialize commit; chough exits 1, SpecSync's `new blank line at EOF` passes through, `git status --porcelain` is empty afterwards, `state.json` holds its pre-check bytes, the requirement text is reverted, the history fragment and verification records are gone); AC2: `tests/change.rs` a_refused_check_keeps_the_agents_own_uncommitted_work (an uncommitted edit and an untracked file survive byte for byte, unstaged and untracked as before) and the `src/change.rs` unit test a_restore_note_names_the_cause_source_and_the_command_to_run_again (the note names `chough change check <id>` and its `--no-commit` shape); AC3: `tests/change.rs` a_committed_check_is_left_alone, a_failed_check_that_wrote_nothing_passes_through_untouched and a_refused_check_outside_git_passes_through. Run with `cargo test --locked` (exit 0) and the tests red first against unmodified `src/change.rs` (exit 101). |

## Where these lessons go

- `specs/cli/cli.3md`
