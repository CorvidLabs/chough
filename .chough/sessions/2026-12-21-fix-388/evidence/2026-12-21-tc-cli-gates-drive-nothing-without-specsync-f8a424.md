---
kind: evidence
id: 2026-12-21-tc-cli-gates-drive-nothing-without-specsync-f8a424
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-gates-drive-nothing-without-specsync]
case_digest: [5c95582a95f8d1a92315bee5373b9de6c85ea04348f42b54fcb49e8acd26cf71]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human
exit_code: 0
tests_run: 1
duration_seconds: 4
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:ccfd8038660cd5b321ddc815d4703aac825dca878a989d0548e5dfbeb23593d3
criteria: [FLOW-23, LIFE-4]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:56:47Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:56:47Z. The raw log stays in the machine-local store.
