---
kind: evidence
id: 2026-12-21-tc-cli-gates-drive-nothing-without-specsync-154f05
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
duration_seconds: 9
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:b5565328db470f4e097cfd03637c670fbc759ba63997abd28e07ccf65c84dbfd
criteria: [FLOW-23, LIFE-4]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:15Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact without_specsync_gates_at_plan_and_accept_drive_nothing_and_close_as_the_human for TC-cli-gates-drive-nothing-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:15Z. The raw log stays in the machine-local store.
