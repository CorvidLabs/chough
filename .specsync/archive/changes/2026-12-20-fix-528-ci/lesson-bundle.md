# Lesson bundle: fix-528-ci

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-528-ci
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: tests/change.rs, src/change.rs
- **Acceptance**: On Linux CI, tests/change.rs::a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected passes: with the dirty non-UTF-8 file under .chough/tmp/, which #526's unrelated-uncommitted refusal exempts, chough change check demo-1 exits 1 and its stderr carries the unprotected note - 'passes through unprotected', 'not valid UTF-8' and 'chough change check demo-1'. And TC-cli-restore-note-wording passes again: after the missing closing brace is restored, both note unit tests are collected and pass (test result: ok. 2 passed).

## Evidence

- Verification commit: `4264de1f8874237b081df27d4da05b7671d268e7`
- Base commit: `c8a94b3527b3c6e89dc73ee2551d723052999b51`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

CI on branch fix/528-refused-check-restores-tree fails one Linux-only test:
`a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected`
(tests/change.rs). The test stages one dirty file whose name is not valid
UTF-8, so #528's pre-check capture cannot read `git status` and the refusal
must say the check passed through unprotected. Since fix-526's
unrelated-uncommitted refusal landed on the branch, that refusal fires
first: the test's dirty file sits at the repository root, is unrelated and
undeclared, so `chough change check` refuses with
`refused:unrelated-uncommitted` before the capture runs - correct behavior
for a real tree - and the test's stderr gets 526's refusal instead of the
"passes through unprotected" note.

The fix the dispatch names: move the dirty non-UTF-8 file under the
`.chough/` records area (`.chough/tmp/`), which `uncommitted_allowed`
exempts from #526's refusal, so the check proceeds to #528's capture, the
capture fails on the non-UTF-8 status bytes, the unprotected note fires,
and the stub's pre-commit refusal passes through. The note's contents are
unchanged in intent; only the file's location moves.

A second defect on the same branch, found while verifying: a missing
closing brace in src/change.rs's test module - introduced by 21ca5612 on
this branch - leaves `a_restore_note_names_the_cause_source_and_the_command_to_run_again`
and `an_unprotected_note_says_why_the_refusal_could_not_be_restored` nested
inside `uncommitted_allowed_covers_the_change_s_own_files`. Rust accepts
nested fn items, so the crate compiles, but neither test is ever collected:
`cargo test --bin chough -- --exact` on either name runs 0 tests, and
case TC-cli-restore-note-wording - which expects "test result: ok. 2
passed" - fails (observed: `chough cases run --environment local
TC-cli-restore-note-wording` recorded outcome failed, observation
2026-12-20-tc-cli-restore-note-wording).

What a session picking this up needs to know:

- The non-UTF-8 test is `#[cfg(target_os = "linux")]`: macOS rejects
  non-UTF-8 filenames at open() (Errno 92, observed on this Mac), so the
  test cannot run locally on macOS; verify it compiles and reason through
  the Linux path, and let Linux CI prove it.
- `git status --porcelain -z` prints paths as raw bytes, so the capture's
  strict `String::from_utf8` is what fails on the dirty name; #526's own
  status read is lossy and therefore never fails there - it only sees the
  file as unrelated.
- The restore never runs for an uncapturable repository: the refusal
  passes through and the tree keeps SpecSync's writes, which is what the
  unprotected note says.

## From the change's testing.md

# Testing

Red first, both defects observed before the fix:

- CI's Linux job fails
  `a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected`
  (the dispatch's report; 526's refusal pre-empts the capture).
- `chough cases run --environment local TC-cli-restore-note-wording`
  recorded outcome failed on 2026-12-20 (observation
  2026-12-20-tc-cli-restore-note-wording): the case's two note unit tests
  are never collected because of the missing closing brace.

After the fix, on this machine (macOS):

- `cargo test --quiet`: the whole suite, exit 0. The Linux-only test does
  not run here by design (`#[cfg(target_os = "linux")]`). On macOS the gated
  body is not compiled at all, so the edited body was type-checked by
  temporarily removing the gate and running `cargo check --test change`:
  that caught a real error in the added assertion (`assert_eq!` on
  `Result<Vec<u8>, io::Error>`, which has no `PartialEq`), fixed to
  `.ok()`/`Some(...)`, after which the check is clean; the gate was then
  restored byte-identically (`git diff` against the commit shows only the
  assertion fix).
- `cargo test --locked --bin chough -- --exact
  change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again
  change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored`:
  both tests collected and passing ("test result: ok. 2 passed") - the red
  above turns green.
- `fledge run fmt`, `fledge run test`, `fledge run lint`: exit 0.
- `chough cases run --environment local` for the refused-check cases
  (TC-cli-refused-check-restores-tree,
  TC-cli-refused-check-keeps-the-agents-work, TC-cli-check-passthrough,
  TC-cli-restore-note-wording) and `chough cases check`: exit 0 / valid.

On Linux CI (the only platform that can run the moved test):

- `cargo test --locked` passes the non-UTF-8 test: the dirty file under
  `.chough/tmp/` is exempt from #526's refusal, the capture fails on the
  non-UTF-8 status bytes, and the test asserts exit 1 plus the unprotected
  note's three fragments ("passes through unprotected", "not valid UTF-8",
  "chough change check demo-1").

`fledge run linux-verify` was not run on this machine: the chough-linux:3
image removes the cargo registry, so the lane rebuilds every dependency from
scratch inside the container, which runs past the 10-minute bound this task
sets for any command. The Linux proof is CI's ubuntu product job, which runs
`cargo test --locked` with the gate active.

The Linux path was reasoned through end to end: `refuse_unrelated_uncommitted`
exempts `.chough/` (uncommitted_allowed, within(".chough")), `status_map`
fails its strict `String::from_utf8` on the raw non-UTF-8 bytes from
`git status --porcelain -z`, `CheckSnapshot::capture` returns
`PreCheck::Unprotected`, the stub's refused materialize commit passes
through, and `unprotected_note` prints the note with the problem and the
re-run command.

## Where these lessons go

- `specs/cli/cli.3md`
