---
kind: evidence
id: 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change-7b23fa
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
duration_seconds: 2
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:83bafd656b4e942b1c1b0b4ce58da4af087e3ecc820da520cdd761f9f849260c
criteria: [FLOW-15, LIFE-4]
requirements: [REQ-cli-038]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:22Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:22Z. The raw log stays in the machine-local store.
