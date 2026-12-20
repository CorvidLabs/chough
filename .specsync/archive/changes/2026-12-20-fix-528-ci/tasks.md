---
change: fix-528-ci
artifact: tasks
---

# Tasks

1. tests/change.rs: move the non-UTF-8 test's dirty file from the repository
   root under `.chough/tmp/` (creating the directory first), so #526's
   unrelated-uncommitted refusal exempts it and the check proceeds to #528's
   capture; keep the note assertions unchanged in intent and adjust anything
   that referenced the old location; state in the test's doc comment why the
   file lives under `.chough/`.
2. src/change.rs: restore the missing closing brace after
   `uncommitted_allowed_covers_the_change_s_own_files`' last assertion so the
   two note unit tests are top-level again and collected; remove the extra
   closing brace the nesting left at the end of the test module.
3. Run the checks: `cargo test --quiet`, `fledge run fmt`, `fledge run test`,
   `fledge run lint`, `chough cases run --environment local` for the
   refused-check cases, `chough cases check`.
4. Add the changelog fragment `changelog.d/2026-12-20-fix-528-ci.md` (the
   session's UTC date).
5. Commit the source with `.chough/` and the change's records on
   fix/528-refused-check-restores-tree.

Human gates and post-verification steps, as plain text (no checkboxes):

- The scope approval for fix-528-ci is a human decision; the gate is opened
  with `chough checkpoint --awaiting-human` and closed only with the human's
  words, recorded by whoever holds the chat.
- The implementation review at accept and `chough change ship` follow the
  approval; the worker does not record approvals.
- Linux CI proves the moved test; macOS cannot run it (Errno 92 on
  non-UTF-8 filenames). Do not push or open a pull request from this task.
