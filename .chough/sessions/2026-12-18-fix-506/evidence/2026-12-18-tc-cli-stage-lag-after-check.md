---
kind: evidence
id: 2026-12-18-tc-cli-stage-lag-after-check
aliases: []
claim: "Ran cargo test --locked --test change -- --exact change_check_names_the_lag_and_the_gate_to_move for TC-cli-stage-lag-after-check: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-stage-lag-after-check]
case_digest: [6a9ae8d3e7072cda9e0afe96620e18431a10b806d27454d5182094800b403e19]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - change_check_names_the_lag_and_the_gate_to_move
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: c218ddce7b54f01410af1bca70f9ab806948f24e
content: 56007368634b5b0cd6f3fc522ac311b066e4115e30a4eb97b6c222b68ce6b525
environment: local-linux-x86_64
fingerprint: sha256:4a81c877e4e4c00ec0924ec17321aab484180a10787c77fe353c8d340958992f
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-081]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-18T02:20:02Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test change -- --exact change_check_names_the_lag_and_the_gate_to_move for TC-cli-stage-lag-after-check: passed (exit 0, tests run 1).**

Recorded as passed in local-linux-x86_64 at revision c218ddce7b54, observed 2026-12-18T02:20:02Z. The raw log stays in the machine-local store.
