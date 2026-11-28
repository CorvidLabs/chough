# Lesson bundle: leak-guard-repo-relative-paths-flagged-as-host-name-leaks

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Leak guard: repo-relative paths flagged as host-name leaks
- **Kind**: BugFix
- **Specs**: records
- **Paths**: src/leaks.rs
- **Acceptance**: For a machine whose host name equals the project's own name: a repo-relative source path in a record value (e.g. a source file path inside the project's source tree, in state.json affected_paths or a case definition) produces NO host-name finding and redacts nothing; an absolute machine path that contains the host name (e.g. a home-directory path) still produces the finding and redacts; chough doctor reaches zero findings on a repo whose source paths embed the host name; the ownership check on affected_paths still passes; tests cover relative vs absolute path matching.

## Evidence

- Verification commit: `a92cc83516be5255cf8ced789520a45ada3af5d3`
- Base commit: `050e2c35b5f4f1f7c16d45e66ca697597803fb80`
- Verified by: `specsync check --spec records`

## From the change's context.md

# Context

Issue: the leak check for committed records (REQ-records-006) flagged a source-tree path as a
host-name leak. On this machine the host name is the project's own short name, so a repo-relative
source path that carries it, such as a source file path inside the project's own source tree in
state or a case definition, read as a host name, and the leak guard's own records could not reach
zero findings (bugs 2026-11-22-leak-guard-flags-the-repo-s-own-directory-name-in-declared and the
second manifestation in the tob clone's bug log, 2026-11-26; the recorded ruling: the project's own
name in its own repo is not a host leak).

The approved design for this change (SPEC SECTION Invariants 7, carried by the approved delta for
this change) scopes the host-name scan's path clause to absolute paths: a match inside a path is a
host leak only when the path is absolute, a leading slash, backslash, drive letter or tilde; a
repo-relative source path that carries the project's own name is the project's own name in its own
repo, not a host, and matches nothing; absolute machine paths, scp-style targets, URL hosts and at
host still match.

Worker: t14z (hc t14z) in the pre-bound session
2026-11-28-2026-11-28-w-leakfix, change
leak-guard-repo-relative-paths-flagged-as-host-name-leaks, implementing the approved design; the
lifecycle stays open for the orchestrator's review.

## From the change's testing.md

# Testing

- `leaks::tests::a_host_name_in_a_repo_relative_source_path_is_no_leak_but_an_absolute_path_is` is
  the regression test: a repo-relative source path holding the short host name yields no host-name
  match, redacts nothing and writes clean, while an absolute machine path, a home path after a tilde
  and an scp-style remote path still are host leaks. It fails before the fix and passes after it.
- `leaks::tests::a_short_all_letter_host_name_is_a_leak_only_in_a_path_a_url_or_user_at_host` keeps
  the ordinary-word, absolute-path, URL, user-at-host and scp placements, and
  `leaks::tests::a_case_definition_may_name_a_temporary_folder` keeps the temporary-path exemption.
- `fledge run fmt` exited 0, `fledge run lint` exited 0, `fledge run test` exited 0; the leak tests
  and the full suite pass.

Human gates (not checkboxes): implementation review.

## Where these lessons go

- `specs/records/context.md`
