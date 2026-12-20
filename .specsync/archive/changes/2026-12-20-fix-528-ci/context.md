---
change: fix-528-ci
artifact: context
---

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
