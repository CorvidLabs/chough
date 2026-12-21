---
kind: evidence
id: 2026-12-21-tc-records-request-for-changes-rule
aliases: []
claim: "Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-request-for-changes-rule]
case_digest: [6eb70108b1bb80a91ce1b2fe7311ffc2093f499b10bbd62420d5d492cc7d4ec1]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - humans
  - "--"
  - "--exact"
  - the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review
exit_code: 101
tests_run: 1
duration_seconds: 13
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 3fa81701ed8fa3176348d22743ab58169e32760e8d1241611f4851229b0c9364
environment: local-macos-arm64
fingerprint: sha256:8a8b14d6748af025445e61eb7df6a380a224758c8e947d641987b8ff9bea8c01
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:37:59Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test humans -- --exact the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review for TC-records-request-for-changes-rule: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:37:59Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review stdout ----
- thread 'the_no_native_help_names_verdict_block_for_a_request_for_changes_at_review' (2352865695) panicked at tests/humans.rs:1201:5:
- the --no-native help does not name --verdict block: --no-native Close a gate that drives a native step without running it: the human's decision is neither an approval nor a review, such as a request for changes --holds <HOLDS> The stage the gates added by --awaiting-human, or the gate --move-gate moves, hold (REQ-cli-030); by default the current stage, and required with --move-gate --drives <DRIVES> The native step the gates added by --awaiting-human, or the gate --move-gate moves, drive when a human closes them: approve, review or none; by default approve for a gate held at plan, review for one held at accept and none otherwise [possible value
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 23 filtered out; finished in 0.26s
