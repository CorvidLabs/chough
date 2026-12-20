---
kind: evidence
id: 2026-12-20-tc-cli-check-passthrough
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_committed_check_is_left_alone a_failed_check_that_wrote_nothing_passes_through_untouched a_refused_check_outside_git_passes_through a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected for TC-cli-check-passthrough: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-check-passthrough]
case_digest: [0e6567b358d17b8c8bc38f6def01fefc225f7c0a817bc4f1e8917d6229c58f05]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_committed_check_is_left_alone
  - a_failed_check_that_wrote_nothing_passes_through_untouched
  - a_refused_check_outside_git_passes_through
  - a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected
exit_code: 0
duration_seconds: 0
revision: 5f748b28704da4380b8f452bd45bd6d9a6bddb26
content: 4e8cfe12e8038f6aa60f9efc0bd40f232a394d255eab192f834067d480b5b20a
environment: local
fingerprint: sha256:629f1a87991b09a0b566f672e9c53cdb124294c6147f6a8bf9c32d9272c010f5
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T04:39:55Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --test change -- --exact a_committed_check_is_left_alone a_failed_check_that_wrote_nothing_passes_through_untouched a_refused_check_outside_git_passes_through a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected for TC-cli-check-passthrough: passed (exit 0).**

Recorded as passed in local at revision 5f748b28704d, observed 2026-12-20T04:39:55Z. The raw log stays in the machine-local store.
