---
kind: evidence
id: 2026-12-21-tc-records-no-native-change-closes-a-scope-gate-1d90ae
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-no-native-change-closes-a-scope-gate]
case_digest: [490088eaca89f05c7e4a8d156dfe46c8b6a5e73885ea64a634f67927007ddce6]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_scope_gate_opened_before_no_native_change_closes_with_no_native_step
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:27739b31a6a897d528d7ed6529442fff8eeea6f7884697fb10d91fffbb2d37d6
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:57:06Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:57:06Z. The raw log stays in the machine-local store.
