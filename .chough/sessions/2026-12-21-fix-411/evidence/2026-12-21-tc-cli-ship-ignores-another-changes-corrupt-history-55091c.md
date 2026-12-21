---
kind: evidence
id: 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-55091c
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-ignores-another-changes-corrupt-history]
case_digest: [042e4ba9c7ccd18baf65fdbb34d0aa869ad9be14e4d5e63fb3dfe0ad3fbd1372]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_runs_when_another_change_was_both_open_and_archived
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 27054d3b1b4ae284f557dacabb7a949bace9540e
content: fd8741c05bc367e7f1ccf2626e8625e5d2b7bc4b861954392e6ca66ea7b1a946
environment: local-macos-arm64
fingerprint: sha256:483d1ba01bb42af07842146853c0c6fdf0d2e559a315d432b5da0d220c745d3b
criteria: [LIFE-21, DRIVE-20]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:13:07Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 27054d3b1b4a, observed 2026-12-21T20:13:07Z. The raw log stays in the machine-local store.
