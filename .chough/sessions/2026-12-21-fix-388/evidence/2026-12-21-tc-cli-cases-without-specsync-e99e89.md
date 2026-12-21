---
kind: evidence
id: 2026-12-21-tc-cli-cases-without-specsync-e99e89
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-cases-without-specsync]
case_digest: [06f60634b3f30da5a9d80e20c00941707589b4934ba3a322c2d528490594fada]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_case_links_no_requirement_only_without_specsync
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:6808559e70918d219c61c96abe88519168cd17de4b76a59635692d5116215e5b
criteria: [LIFE-4]
requirements: [REQ-cli-009]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:18Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:18Z. The raw log stays in the machine-local store.
