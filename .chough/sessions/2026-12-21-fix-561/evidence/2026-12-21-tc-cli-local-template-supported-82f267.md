---
kind: evidence
id: 2026-12-21-tc-cli-local-template-supported-82f267
aliases: []
claim: "Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-local-template-supported]
case_digest: [3fe8a391ecade92cf19eb3245a6ef417216e0dd3c261a5c3a41c86d9a8a00000]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - integrations
  - "--"
  - "--exact"
  - no_integration_doc_still_calls_the_local_template_unqualified
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 742250018d1737e02c7f746aed4e95dc56e93b69
content: 858192d4566557efc2c8acec496a174f8bc5dc4843bb1fa34a74cc84e057e7e4
environment: local-macos-arm64
fingerprint: sha256:82711eda50bb324c50198bb5386d7d2211c5053118dc8b949ab8414a85a65158
criteria: [LIFE-22, LIFE-24]
requirements: [REQ-cli-065]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:03:07Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 742250018d17, observed 2026-12-21T21:03:07Z. The raw log stays in the machine-local store.
