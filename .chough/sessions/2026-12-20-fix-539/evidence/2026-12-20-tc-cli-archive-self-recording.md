---
kind: evidence
id: 2026-12-20-tc-cli-archive-self-recording
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact the_archive_step_records_itself_in_its_own_commit_or_pending_marker for TC-cli-archive-self-recording: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-archive-self-recording]
case_digest: [2c35d44865539d43e8f3f2aa0f43162d9c98737721bc581b6af05edf0158927a]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - the_archive_step_records_itself_in_its_own_commit_or_pending_marker
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
fingerprint: sha256:d90a2acb3965bfdd0dec6fdd1e4464e22704698dbe55ef18e1403ac1c3c0f97e
criteria: [KNOW-24]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:01:46Z
actor:
  - terminal: t2bb
---
**Ran cargo test --locked --test sessions -- --exact the_archive_step_records_itself_in_its_own_commit_or_pending_marker for TC-cli-archive-self-recording: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:01:46Z. The raw log stays in the machine-local store.
