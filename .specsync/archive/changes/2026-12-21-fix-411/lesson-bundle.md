# Lesson bundle: fix-411

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 411
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/change.rs, tests/change.rs, docs/cli.md, .chough/cases/cli.ship-refuses-a-corrupt-history.cases.toml, .chough/cases/cli.gates-and-pins.cases.toml, .chough/cases/cli.ship-ignores-another-changes-corrupt-history.cases.toml, changelog.d/2026-12-21-fix-411.md, tests/spec_split.rs
- **Acceptance**: change ship refuses as refused:corrupt-history only when a commit between the change's base and HEAD holds the shipping change's own id both open and archived; a commit holding another change both ways, as a stacked branch that merged main after its base was squash-merged leaves, no longer stops the ship, which runs specsync change ship; the shallow-clone, unreadable-commit and unreadable-tree refusals and the whole-range check are kept (red then green in tests/change.rs)

## Evidence

- Verification commit: `92f226ef051660067ac3d96f9ce35e53a1066435`
- Base commit: `0af4a3558677be97c447b514f617cdf0820b3564`
- Verified by: `specsync check --spec cli --spec history`

## From the change's context.md

# Context

#298 and #400 added a pre-ship check to `chough change ship`: it refuses as
`refused:corrupt-history` when any commit from the change's base to HEAD holds any
change other than the shipping one both open and archived, because SpecSync 6.3.0 then
read every archived change as `corrupt-history` and the ship stopped halfway.

SpecSync fixed that in 6.4.2 (CorvidLabs/spec-sync#1104, PR #1114): a change whose
records fail validation decides only its own terminal evidence, and "check, review and
finalize of a third change run as before" (spec-sync's
`tests/integration/terminal_evidence_isolation.rs` at v6.4.4). Chough pins 6.4.4, so
the check now refuses ships that would succeed. A field report on #411 (2026-12-21,
chough 0.6.7, specsync 6.4.3) shows the common case: PR B stacked on PR A, A
squash-merged, main merged into B, so the merge commit holds A both open and archived,
and B's ship is refused although nothing is wrong with B.

The issue says the change that moves the pin has to narrow the check to the shipping
change's own id, or remove it. A change kept both ways is still its own failure in
SpecSync 6.4.4, so the check stays for the shipping change's own id.

## From the change's design.md

# Design

`changes_both_ways(git, commit, id)` in `src/change.rs` today returns every change
other than `id` that `commit` holds both open and archived. It becomes
`holds_both_ways(git, commit, id) -> Option<bool>`: whether `commit` holds `id` itself
both open and archived, by the two `state.json` files, as SpecSync counts them (#333).
`refuse_corrupt_history` keeps everything else: the whole base..HEAD range, the cached
per-tree reads, the shallow-clone, unreadable-commit and unreadable-tree refusals, the
squash-merged base note, and the refusal's wording, which now always names `id`.

Rejected: removing the check (SpecSync still reads the shipping change's own both-ways
history as corrupt, and only after archiving); keeping a list of other changes as a
warning (they no longer affect this ship, so it would be noise).

## From the change's testing.md

# Testing

In `tests/change.rs`:

- New, red before the fix: a stacked-branch history where a commit holds another change
  both open and archived; the ship runs `specsync change ship a5` and says no
  `refused:corrupt-history`.
- The four existing refusal tests (`ship_refuses_a_history_with_a_change_both_open_and_archived`,
  `ship_checks_the_whole_history_and_goes_on_without_a_base`,
  `an_unreadable_change_folder_tree_is_never_read_as_absent` and the #333 leftover
  test) keep their assertions, with the both-ways change being the shipping change
  `a5` itself.

Cases: TC-cli-ship-refuses-a-corrupt-history and the gates-and-pins cases keep their
bindings; a new TC-cli-ship-ignores-another-changes-corrupt-history binds the new test.
Then `fledge lanes run verify` and `cargo test`.

## Where these lessons go

- `specs/cli/cli.3md`
