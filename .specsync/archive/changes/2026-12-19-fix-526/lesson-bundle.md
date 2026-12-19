# Lesson bundle: fix-526

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 526
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/change.rs, tests/change.rs, tests/native.rs, changelog.d/2026-12-19-fix-526.md
- **Acceptance**: With an undeclared uncommitted file in the working tree, chough change check <id> refuses with exit 1 as refused:unrelated-uncommitted, names the file and the stash-or-commit command, runs no SpecSync, writes no baseline and leaves the tree untouched; with only the change's own files uncommitted, the check runs SpecSync as before, passing its output and exit code through unchanged (#526).

## Evidence

- Verification commit: `a7173927fdd23da426c5244aecf7cc3f742b4239`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Issue #526 (Jackdaw process audit wave 1): `chough change check <id>`, which runs `specsync change check <id> --commit`, sweeps an unrelated uncommitted file into its `chore(lifecycle): materialize <id>` commit, because SpecSync's lifecycle commit takes every tracked edit in the tree. Reproduced at chough 0.6.7 with SpecSync 6.4.0: a dirtied, undeclared README.md rode into the materialize commit beside the materialized spec and the change's records.

Constraints from the issue's Expected: the check never commits a file outside the change's declared paths and Chough's own records; before SpecSync runs, Chough refuses when the working tree has uncommitted changes outside them, names the files, and gives the command (`git stash push -- <files>` or commit them first); nothing is written or committed on that refusal. Preference: refuse, not warn. Part of "never waste a commit": a command that commits validates first.

The issue's related comment (a committed out-of-scope change still reported verified under `--no-commit`) is a second manifestation the comment itself marks as "could", outside this wave-1 fix direction.

## From the change's testing.md

# Testing

- `change_check_refuses_unrelated_uncommitted_files_before_specsync_runs` (tests/change.rs): red first, verified by reverting `src/change.rs` to the base code, where the check exits 0 and SpecSync runs. With the fix, `chough change check fix-526` and the same with `--no-commit` each refuse with exit 1, naming the dirtied README.md and the untracked scratch.txt and giving `git stash push -u -- <files>`; the stub leaves no `.stub-argv` (SpecSync unrun), no direct-write baseline exists, and the tree is byte-identical.
- `change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted` (tests/change.rs): a declared edit, a declared new test, the change's workspace, a `.chough/` session file and materialized spec text, all uncommitted, still run SpecSync with the exact arguments `change check fix-526 --commit`.
- `uncommitted_files_parses_porcelain_z_entries` and `uncommitted_allowed_covers_the_change_s_own_files` (src/change.rs): the status parser over plain, untracked and rename entries, and the allowed set including near-name prefixes and both spellings of a hyphenated spec folder.
- `a_refused_exclusion_list_names_the_overlapping_change` (tests/native.rs): SpecSync's exclusion-list refusal still passes through unchanged; the harness commits its sdd.json edit first, as #526's preflight requires.
- Checks run: `cargo test --locked` (the full suite exceeds a 10-minute single command on this machine, so it ran in chunks: every target green, 0 failures), `fledge run fmt` exit 0, `fledge run lint` exit 0.

## Where these lessons go

- `specs/cli/cli.3md`
