---
change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
artifact: testing
---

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
