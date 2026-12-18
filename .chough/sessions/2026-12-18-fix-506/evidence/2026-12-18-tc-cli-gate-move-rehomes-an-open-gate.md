---
kind: evidence
id: 2026-12-18-tc-cli-gate-move-rehomes-an-open-gate
aliases: []
claim: "Ran cargo test --locked --test checkpoint -- --exact move_gate_rehomes_an_open_gate_without_closing_it for TC-cli-gate-move-rehomes-an-open-gate: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-gate-move-rehomes-an-open-gate]
case_digest: [2b500b44e8384d3cc0e7519b2cabe3ee18a7ddcfba8271b479b54f08b9ce33cf]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - checkpoint
  - "--"
  - "--exact"
  - move_gate_rehomes_an_open_gate_without_closing_it
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: c218ddce7b54f01410af1bca70f9ab806948f24e
content: 56007368634b5b0cd6f3fc522ac311b066e4115e30a4eb97b6c222b68ce6b525
environment: local-linux-x86_64
fingerprint: sha256:ae600dc7f4487b9d3a94533f9841ecaab45f947b28b543be8f06bfb293b3463c
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-030]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-18T02:19:52Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test checkpoint -- --exact move_gate_rehomes_an_open_gate_without_closing_it for TC-cli-gate-move-rehomes-an-open-gate: passed (exit 0, tests run 1).**

Recorded as passed in local-linux-x86_64 at revision c218ddce7b54, observed 2026-12-18T02:19:52Z. The raw log stays in the machine-local store.
