---
kind: evidence
id: 2026-12-20-tc-cli-restore-note-wording-aa6010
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
revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
content: e636bb80084c08759b75483d56741100fa53d2bd85f7be2dac15dc4aa4134c16
environment: local
fingerprint: sha256:51331cf41750317a04e380e686538030579f6d2f494845a02135bf24b3be3e34
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T03:39:14Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --bin chough -- --exact change::tests::a_restore_note_names_the_cause_source_and_the_command_to_run_again change::tests::an_unprotected_note_says_why_the_refusal_could_not_be_restored for TC-cli-restore-note-wording: passed (exit 0).**

Recorded as passed in local at revision c8a94b3527b3, observed 2026-12-20T03:39:14Z. The raw log stays in the machine-local store.
