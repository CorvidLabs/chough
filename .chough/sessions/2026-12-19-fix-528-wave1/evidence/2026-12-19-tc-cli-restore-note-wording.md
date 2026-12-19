---
kind: evidence
id: 2026-12-19-tc-cli-restore-note-wording
aliases: []
claim: "Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: passed (exit 0)."
result: passed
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
revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
content: 89ab73720a7fd7cdbbed93630d966fa544e295d01e3fac5f70cac2811abfdf30
environment: local
fingerprint: sha256:14d8512751097dd0f76ec7fc3cc39bd361c63f7f264cb3b0423a6d39ed9a7ae3
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:18:25Z
actor:
  - terminal: t26h
---
**Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: passed (exit 0).**

Recorded as passed in local at revision 2d8f64779896, observed 2026-12-19T18:18:25Z. The raw log stays in the machine-local store.
