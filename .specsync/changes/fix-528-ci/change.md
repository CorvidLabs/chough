---
id: fix-528-ci
state: verifying
type: bug_fix
base_commit: c8a94b3527b3c6e89dc73ee2551d723052999b51
---

# Fix-528-ci

## Intent

fix-528-ci

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- On Linux CI, tests/change.rs::a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected passes: with the dirty non-UTF-8 file under .chough/tmp/, which #526's unrelated-uncommitted refusal exempts, chough change check demo-1 exits 1 and its stderr carries the unprotected note - 'passes through unprotected', 'not valid UTF-8' and 'chough change check demo-1'. And TC-cli-restore-note-wording passes again: after the missing closing brace is restored, both note unit tests are collected and pass (test result: ok. 2 passed).

## No-spec Rationale

Test-only fix; REQ-cli-084 behavior is unchanged. The Linux-only non-UTF-8 refused-check test moves its dirty file under .chough/, which #526's unrelated-uncommitted refusal exempts, so the check proceeds to #528's capture and the unprotected note fires; and a missing closing brace in src/change.rs's test module - introduced by 21ca5612 on this branch - silently nested two note unit tests inside another test, so TC-cli-restore-note-wording collects 0 tests and fails. No requirement text or contract changes.
