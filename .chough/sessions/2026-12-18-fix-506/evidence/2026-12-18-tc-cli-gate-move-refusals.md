---
kind: evidence
id: 2026-12-18-tc-cli-gate-move-refusals
aliases: []
claim: "Ran cargo test --locked --test checkpoint -- --exact move_gate_refuses_what_it_cannot_move for TC-cli-gate-move-refusals: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-gate-move-refusals]
case_digest: [fc4af46370d15c37fca5a687331efa223cfedf5471e80496acebd6565ff2793f]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - checkpoint
  - "--"
  - "--exact"
  - move_gate_refuses_what_it_cannot_move
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: c218ddce7b54f01410af1bca70f9ab806948f24e
content: 56007368634b5b0cd6f3fc522ac311b066e4115e30a4eb97b6c222b68ce6b525
environment: local-linux-x86_64
fingerprint: sha256:ed569aece3b15f05fd59e5fe96dbf7c86406fad0818a11203696fd5d3eb8928c
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-18T02:19:54Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test checkpoint -- --exact move_gate_refuses_what_it_cannot_move for TC-cli-gate-move-refusals: passed (exit 0, tests run 1).**

Recorded as passed in local-linux-x86_64 at revision c218ddce7b54, observed 2026-12-18T02:19:54Z. The raw log stays in the machine-local store.
