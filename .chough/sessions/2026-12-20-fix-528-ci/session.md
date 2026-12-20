---
kind: session
id: 2026-12-20-fix-528-ci
aliases: [fix-528-ci]
objective: "Fix chough #528's Linux-only CI test failure on fix/528-refused-check-restores-tree: the refused-check non-UTF-8 path test's dirty file moves under .chough/ so #526's unrelated-uncommitted refusal no longer pre-empts #528's capture; test-only, no spec change"
intent_scope: ""
modules: []
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: fix-528-ci
pr: ""
criteria: [FLOW-14]
requirements: []
cases: [TC-cli-restore-note-wording, TC-cli-refused-check-non-utf8-path-unprotected]
design: []
files: []
observations:
  - 2026-12-20-tc-cli-restore-note-wording
  - 2026-12-20-tc-cli-restore-note-wording-aa6010
  - 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected
  - 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579
  - 2026-12-20-correction-to-the-context-of-observation-2026-12-20-tc-cli
bugs: []
blockers: []
waiting_on_human:
  - gate: "Approve the scope of fix-528-ci (chough #528 CI test fix: non-UTF-8 test file under .chough/, brace repair, test-only)"
    holds: plan
    drives: approve
    opened: 2026-12-20T03:13:16Z
run_consents: []
next: "Human scope approval for fix-528-ci: the gate is open and holds plan; close it only with Leif's words recorded through Chough, then advance the stages while the native change is live and finish with chough change ship; Linux CI proves the moved test"
---
# Fix chough #528's Linux-only CI test failure on fix/528-refused-check-restores-tree: the refused-check non-UTF-8 path test's dirty file moves under .chough/ so #526's unrelated-uncommitted refusal no longer pre-empts #528's capture; test-only, no spec change

## Goal

Fix chough #528's Linux-only CI test failure on fix/528-refused-check-restores-tree: the refused-check non-UTF-8 path test's dirty file moves under .chough/ so #526's unrelated-uncommitted refusal no longer pre-empts #528's capture; test-only, no spec change

## Where it stands

- Fix implemented and verified: the Linux-only non-UTF-8 refused-check test's dirty file moved under .chough/tmp/ (#526 exempts it, so #528's capture runs and the unprotected note fires) with an added assertion the dirty file survives; the missing closing brace in src/change.rs's test module restored (introduced by 21ca5612 on this branch), reviving the two note unit tests - TC-cli-restore-note-wording recorded failed before the fix and passed after; new case TC-cli-refused-check-non-utf8-path-unprotected (Linux-only) and fragment changelog.d/2026-12-20-fix-528-ci.md. Checks: cargo test --quiet exit 0, fledge run fmt/test/lint exit 0, chough cases check valid true, chough cases run --environment local TC-cli-restore-note-wording passed
- The Linux-gated test body type-checked by temporarily removing the cfg gate (cargo check --test change): caught and fixed a compile error in the added assertion (assert_eq! on Result<Vec<u8>, io::Error> has no PartialEq; fixed to .ok()/Some(...)), gate restored byte-identically; fledge run linux-verify not run locally - the container rebuilds dependencies from scratch, past the task's 10-minute bound - recorded in testing.md and a corrective observation

## Decisions and why

- Dispatch t1x6 names the fix: move the test's dirty non-UTF-8 file under .chough/ so 526's refusal does not pre-empt 528's capture, adjust assertions, note contents unchanged in intent. The brace repair joins this change because TC-cli-restore-note-wording - a repo check on this branch - fails without it (observed 2026-12-20), and 21ca5612 on this branch introduced it

## What was verified

- [Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: failed (exit 0).](evidence/2026-12-20-tc-cli-restore-note-wording.md)
- [Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: passed (exit 0).](evidence/2026-12-20-tc-cli-restore-note-wording-aa6010.md)
- [Ran cargo test --locked --test change -- --exact a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected for TC-cli-refused-check-non-utf8-path-unprotected: failed (exit 0).](evidence/2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected.md)
- [TC-cli-refused-check-non-utf8-path-unprotected is Linux-only and cannot prove itself on this Mac: its bound test is #\[cfg(target_os = "linux")\] and macOS rejects non-UTF-8 filenames at open() (Errno 92), so cargo test collects 0 tests here. The earlier 'local' run of the case recorded failed solely because the expected output fragments were absent - the test did not fail, it did not run. The fix is verified locally by the full cargo test suite, the revived note unit tests (TC-cli-restore-note-wording passed) and fledge run linux-verify on the committed HEAD, which runs the Linux test inside chough-linux:3; the case itself belongs to local-linux-aarch64 or ci-linux.](evidence/2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579.md)
- [Correction to the context of observation 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected-010579: fledge run linux-verify was NOT run on this machine. The chough-linux:3 image removes the cargo registry, so the lane rebuilds every dependency from scratch inside the container, past the 10-minute bound this task sets for any command. What was verified locally: cargo test --quiet (whole suite, exit 0), fledge run fmt/test/lint (exit 0), chough cases check (valid), chough cases run --environment local TC-cli-restore-note-wording (passed), and a type-check of the Linux-gated test body by temporarily removing the cfg gate and running cargo check --test change - which caught and fixed a compile error in the added assertion (assert_eq! on Result<Vec<u8>, io::Error>, no PartialEq), the gate then restored byte-identically. The Linux runtime proof is CI's ubuntu job.](evidence/2026-12-20-correction-to-the-context-of-observation-2026-12-20-tc-cli.md)

## Open threads

## Timeline

- 2026-12-20T03:01:00Z · start · intent → intent · Fix chough #528's Linux-only CI test failure on fix/528-refused-check-restores-tree: the refused-check non-UTF-8 path test's dirty file moves under .chough/ so #526's unrelated-uncommitted refusal no longer pre-empts #528's capture; test-only, no spec change ^t-4610c5
  - revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
  - by: unknown agent (hc t29c)
- 2026-12-20T03:03:52Z · advance · intent → design ·  ^t-004570
  - revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
  - by: unknown agent (hc t29c)
- 2026-12-20T03:03:52Z · skip · design → plan · no visuals or interactions change: a Linux-only test setup fix and a brace repair in test code ^t-0f3f68
  - revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
  - by: unknown agent (hc t29c)
- 2026-12-20T03:13:16Z · gate-opened · plan → plan · Approve the scope of fix-528-ci (chough #528 CI test fix: non-UTF-8 test file under .chough/, brace repair, test-only) ^t-957d9f
  - native_change: fix-528-ci
  - revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
  - holds: plan
  - drives: approve
  - by: unknown agent (hc t29c)
