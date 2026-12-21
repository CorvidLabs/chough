---
kind: evidence
id: 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-c05546
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-manual-evidence-counts-without-a-native-change]
case_digest: [72200618e9bc493c3b9e5eca83a3f4f9f97414847d70d2255f548dc0b4dc66cf]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_passing_evidence_add_counts_at_test_without_a_native_change
exit_code: 0
tests_run: 1
duration_seconds: 3
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:f27dca11a2dea1814d66c84e43f2a21cd7f2135c75f0852db30f87a9e0bcaea0
criteria: [FLOW-15, LIFE-4]
requirements: [REQ-cli-038]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:56:56Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:56:56Z. The raw log stays in the machine-local store.
