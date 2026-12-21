---
kind: evidence
id: 2026-12-21-tc-cli-run-lines-without-specsync-1c646d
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
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:470e48ecbd8120cbcdef6e8e2e668bbdcc9b94ea4332a2bce96f0d262d1c4e9f
criteria: [LIFE-4]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:56:59Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact next_shows_a_run_line_at_plan_build_and_accept_without_specsync for TC-cli-run-lines-without-specsync: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:56:59Z. The raw log stays in the machine-local store.
