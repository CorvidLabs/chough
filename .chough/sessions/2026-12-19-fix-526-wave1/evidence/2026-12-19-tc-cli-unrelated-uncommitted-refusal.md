---
kind: evidence
id: 2026-12-19-tc-cli-unrelated-uncommitted-refusal
aliases: []
claim: "Ran cargo test --locked --test change -- --exact change_check_refuses_unrelated_uncommitted_files_before_specsync_runs for TC-cli-unrelated-uncommitted-refusal: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-unrelated-uncommitted-refusal]
case_digest: [23dbc5f35abaf2a208620d9306ca6e9f5149a510ba005a1c576cc4a37037e838]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - change_check_refuses_unrelated_uncommitted_files_before_specsync_runs
exit_code: 0
duration_seconds: 0
revision: 6cc65eeaa6e86327d136980a74775dbc424b002d
content: c6ce7640c5ae604a6c297d3abe2b284ea427700e65ac39b061a7d2039970efd3
environment: local
fingerprint: sha256:f2a3c1714951b6c85739d57ce1a76ed48afc9d801e0dd725c310be79ead58647
criteria: [DRIVE-4]
requirements: [REQ-cli-085]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T17:54:20Z
actor:
  - terminal: t26g
---
**Ran cargo test --locked --test change -- --exact change_check_refuses_unrelated_uncommitted_files_before_specsync_runs for TC-cli-unrelated-uncommitted-refusal: passed (exit 0).**

Recorded as passed in local at revision 6cc65eeaa6e8, observed 2026-12-19T17:54:20Z. The raw log stays in the machine-local store.
