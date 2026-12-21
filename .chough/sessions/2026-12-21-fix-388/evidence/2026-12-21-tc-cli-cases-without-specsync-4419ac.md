---
kind: evidence
id: 2026-12-21-tc-cli-cases-without-specsync-4419ac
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
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:0bd44b02a67109651c2835fc93ddbbd7b7f817b481459039b86392832bc8fc1a
criteria: [LIFE-4]
requirements: [REQ-cli-009]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:56:50Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:56:50Z. The raw log stays in the machine-local store.
