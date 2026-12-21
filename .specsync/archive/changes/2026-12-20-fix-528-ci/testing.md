---
change: fix-528-ci
artifact: testing
---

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
