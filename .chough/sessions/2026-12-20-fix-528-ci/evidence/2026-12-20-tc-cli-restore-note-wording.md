---
kind: evidence
id: 2026-12-20-tc-cli-restore-note-wording
aliases: []
claim: "Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: failed (exit 0)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-restore-note-wording]
case_digest: [e152a6756eaf6a05b328ad3b629e43e7736adf6e849d96ca2f14863f79e4b32b]
command:
  - cargo
  - test
  - "--locked"
  - "--bin"
  - chough
  - "--"
  - "--exact"
  - change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again
  - change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored
exit_code: 0
duration_seconds: 0
revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
content: 7c4ab268586184b8ca66e34496f06edf1a9a5bf48541b2194d476f542824f59b
environment: local
fingerprint: sha256:b7459dc420a7a1194daa0f9e1e8d241e527e55046617d31b52444f6086e5a4e8
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - "expected output missing: \"test change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again ... ok\", \"test change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored ... ok\", \"test result: ok. 2 passed\""
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T03:02:20Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: failed (exit 0).**

Recorded as failed in local at revision c8a94b3527b3, observed 2026-12-20T03:02:20Z. The raw log stays in the machine-local store.

## Why it failed

- The expected output was missing: "test change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again ... ok", "test change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored ... ok", "test result: ok. 2 passed".

## Key failing lines

- warning: cannot test inner items
-     --> src/change.rs:2430:5
-      |
- 2430 |     #[test]
-      |     ^^^^^^^
- warning: function `a_restore_note_names_the_cause_source_and_the_command_to_run_again` is never used
-     --> src/change.rs:2398:8
-      |
- 2398 |     fn a_restore_note_names_the_cause_source_and_the_command_to_run_again() {
-      |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
-      |
-      = note: `#[warn(dead_code)]` (part of `#[warn(unused)]`) on by default
- warning: function `an_unprotected_note_says_why_the_refusal_could_not_be_restored` is never used
-     --> src/change.rs:2431:8
-      |
- 2431 |     fn an_unprotected_note_says_why_the_refusal_could_not_be_restored() {
-      |        ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
- warning: `chough` (bin "chough" test) generated 4 warnings
-     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.11s
-      Running unittests src/main.rs (target/debug/build/chough/b101d51b246328e2/out/chough-b101d51b246328e2)
