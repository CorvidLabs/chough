---
kind: evidence
id: 2026-12-19-tc-cli-check-passthrough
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
revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
content: 89ab73720a7fd7cdbbed93630d966fa544e295d01e3fac5f70cac2811abfdf30
environment: local
fingerprint: sha256:9d5141c9db0a83a27f14f9534c84a034b31b89674b2d6e0ef9fa4f5ebeb93e8e
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:18:23Z
actor:
  - terminal: t26h
---
**Ran cargo test --locked --test change -- --exact a_committed_check_is_left_alone a_failed_check_that_wrote_nothing_passes_through_untouched a_refused_check_outside_git_passes_through a_refused_check_when_the_repository_state_cannot_be_read_says_it_is_unprotected for TC-cli-check-passthrough: passed (exit 0).**

Recorded as passed in local at revision 2d8f64779896, observed 2026-12-19T18:18:23Z. The raw log stays in the machine-local store.
