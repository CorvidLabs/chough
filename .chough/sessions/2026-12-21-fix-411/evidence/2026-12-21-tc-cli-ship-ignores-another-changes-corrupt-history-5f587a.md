---
kind: evidence
id: 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-5f587a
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
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 9ab9a7f4ce219feb0b2b67b9a330a74781374a068288c584cc4ccf75b67de8cf
environment: local-macos-arm64
fingerprint: sha256:a1ec69a6fdf1b25f69ec9b65e5b7dd606750baab6f2330d225bac7b5783a8b56
criteria: [LIFE-21, DRIVE-20]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:05:16Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:05:16Z. The raw log stays in the machine-local store.
