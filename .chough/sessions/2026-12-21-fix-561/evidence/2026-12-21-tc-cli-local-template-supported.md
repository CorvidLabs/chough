---
kind: evidence
id: 2026-12-21-tc-cli-local-template-supported
aliases: []
claim: "Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 12
revision: 742250018d1737e02c7f746aed4e95dc56e93b69
content: 0c81ae4371fa517c2b354e0e1dc671773f63414b9a7be6b504a46030f67b90df
environment: local-macos-arm64
fingerprint: sha256:4ae621557c1b43d9e8b641242d8d1729263f22345b48005e5f941cc2d4cd4a9a
criteria: [LIFE-22, LIFE-24]
requirements: [REQ-cli-065]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:02:33Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test integrations -- --exact no_integration_doc_still_calls_the_local_template_unqualified for TC-cli-local-template-supported: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 742250018d17, observed 2026-12-21T21:02:33Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- no_integration_doc_still_calls_the_local_template_unqualified stdout ----
- thread 'no_integration_doc_still_calls_the_local_template_unqualified' (2354739244) panicked at tests/integrations.rs:426:9:
- integrations/README.md still calls a template unqualified
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 7 filtered out; finished in 0.00s
