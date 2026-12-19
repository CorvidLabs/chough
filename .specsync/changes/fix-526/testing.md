---
change: fix-526
artifact: testing
---

# Testing

- `change_check_refuses_unrelated_uncommitted_files_before_specsync_runs` (tests/change.rs): red first, verified by reverting `src/change.rs` to the base code, where the check exits 0 and SpecSync runs. With the fix, `chough change check fix-526` and the same with `--no-commit` each refuse with exit 1, naming the dirtied README.md and the untracked scratch.txt and giving `git stash push -u -- <files>`; the stub leaves no `.stub-argv` (SpecSync unrun), no direct-write baseline exists, and the tree is byte-identical.
- `change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted` (tests/change.rs): a declared edit, a declared new test, the change's workspace, a `.chough/` session file and materialized spec text, all uncommitted, still run SpecSync with the exact arguments `change check fix-526 --commit`.
- `uncommitted_files_parses_porcelain_z_entries` and `uncommitted_allowed_covers_the_change_s_own_files` (src/change.rs): the status parser over plain, untracked and rename entries, and the allowed set including near-name prefixes and both spellings of a hyphenated spec folder.
- `a_refused_exclusion_list_names_the_overlapping_change` (tests/native.rs): SpecSync's exclusion-list refusal still passes through unchanged; the harness commits its sdd.json edit first, as #526's preflight requires.
- Checks run: `cargo test --locked` (the full suite exceeds a 10-minute single command on this machine, so it ran in chunks: every target green, 0 failures), `fledge run fmt` exit 0, `fledge run lint` exit 0.