---
kind: evidence
id: 2026-12-21-tc-cli-ship-ignores-a-leftover-of-its-own-archive
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_runs_with_a_leftover_file_of_an_archived_change for TC-cli-ship-ignores-a-leftover-of-its-own-archive: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-ignores-a-leftover-of-its-own-archive]
case_digest: [afa286664f8dcbb3825a8ff906713d7e1bc5fa3af513c742d1b8fe397edca0b1]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_runs_with_a_leftover_file_of_an_archived_change
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 27054d3b1b4ae284f557dacabb7a949bace9540e
content: fd8741c05bc367e7f1ccf2626e8625e5d2b7bc4b861954392e6ca66ea7b1a946
environment: local-macos-arm64
fingerprint: sha256:ad294716fa3870883cd6478aad1c738e88d6ccd2c3743b9567795ce105cce661
criteria: [LIFE-21, DRIVE-20]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:13:03Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_runs_with_a_leftover_file_of_an_archived_change for TC-cli-ship-ignores-a-leftover-of-its-own-archive: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 27054d3b1b4a, observed 2026-12-21T20:13:03Z. The raw log stays in the machine-local store.
