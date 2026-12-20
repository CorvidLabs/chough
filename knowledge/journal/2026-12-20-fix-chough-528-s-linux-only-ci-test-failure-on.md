---
id: 2026-12-20-fix-chough-528-s-linux-only-ci-test-failure-on
title: "Fix chough #528's Linux-only CI test failure on…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T04:50:58Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-20-fix-528-ci.md
  - .specsync/archive/changes/2026-12-20-fix-528-ci/
record: .chough/archive/sessions/2026-12-20-fix-528-ci.md
actor:
  - terminal: t1x6
---
# Fix chough #528's Linux-only CI test failure on…

Fix chough #528's Linux-only CI test failure on fix/528-refused-check-restores-tree: the refused-check non-UTF-8 path test's dirty file moves under .chough/ so #526's unrelated-uncommitted refusal no longer pre-empts #528's capture; test-only, no spec change

Why: Dispatch t1x6 names the fix: move the test's dirty non-UTF-8 file under .chough/ so 526's refusal does not pre-empt 528's capture, adjust assertions, note contents unchanged in intent. The brace repair joins this change because TC-cli-restore-note-wording - a repo check on this branch - fails without it (observed 2026-12-20), and 21ca5612 on this branch introduced it

Verified: Ran cargo test --locked --test change -- --exact a_committed_check_is_left_alone a_failed_check_that_wrote_nothing_passes_through_untouched a_refused_check_outside_git_passes_through a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected for TC-cli-check-passthrough: passed (exit 0).

Read more: [the story](../../.chough/archive/sessions/2026-12-20-fix-528-ci.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-528-ci/)
