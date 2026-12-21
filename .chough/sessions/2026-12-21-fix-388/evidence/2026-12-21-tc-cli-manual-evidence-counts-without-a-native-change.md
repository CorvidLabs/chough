---
kind: evidence
id: 2026-12-21-tc-cli-manual-evidence-counts-without-a-native-change
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 1
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:959b5553b31d3f3c1bd4998613337069c3bf9b90d5ebe4f5b8e61ebd914a2df5
criteria: [FLOW-15, LIFE-4]
requirements: [REQ-cli-038]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:41Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_passing_evidence_add_counts_at_test_without_a_native_change for TC-cli-manual-evidence-counts-without-a-native-change: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:41Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_passing_evidence_add_counts_at_test_without_a_native_change stdout ----
- thread 'a_passing_evidence_add_counts_at_test_without_a_native_change' (2358403093) panicked at tests/without_specsync.rs:273:5:
- assertion `left == right` failed: {"action":"Continue test: Read scoped intent and native status, then choose the next action within the authorized scope. Select the cases this work affects with `chough cases select --requirement <id>` (or --criterion, --path), run each with `chough cases run <case-id> --environment <env>`, and record a failed run with `chough bug add`.","command":"chough cases run <case-id> --environment <env>","reason":"Recorded test evidence is needed before accept: run the affected cases or record a manual result with `chough evidence add`; native verification is not product proof."}
-   left: String("chough cases run <case-id> --environment <env>")
-  right: "chough stage advance"
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 1.42s
