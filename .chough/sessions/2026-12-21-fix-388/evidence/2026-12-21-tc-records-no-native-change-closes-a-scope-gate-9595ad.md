---
kind: evidence
id: 2026-12-21-tc-records-no-native-change-closes-a-scope-gate-9595ad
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
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:c953ca4d57a21d758b988e4fac42781b13e27aa46b689809fea90e1682ca3e67
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:32Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_scope_gate_opened_before_no_native_change_closes_with_no_native_step for TC-records-no-native-change-closes-a-scope-gate: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:32Z. The raw log stays in the machine-local store.
