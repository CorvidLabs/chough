---
kind: evidence
id: 2026-12-21-tc-cli-run-lines-without-specsync-7d1918
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-run-lines-without-specsync]
case_digest: [1a4724969a04f7199d0f2c3fa9f55fdd990cc4c3c22c6db9b0a707f484fd6a61]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - next_shows_a_run_line_at_plan_build_and_accept_without_specsync
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:86e67725112685de4634ec0c2cccc61329dea660ab783ce1070f55f6160fc412
criteria: [LIFE-4]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:26Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:26Z. The raw log stays in the machine-local store.
