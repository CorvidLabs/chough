---
kind: evidence
id: 2026-12-17-tc-cli-doctor-relayed-bound-8cc697
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_bounds_the_relayed_approvals_list for TC-cli-doctor-relayed-bound: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-relayed-bound]
case_digest: [8cb28d7a483e22ab7059cdf772cb4d987ec555ccd79a4a944fa46a29d58c6534]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_bounds_the_relayed_approvals_list
exit_code: 0
duration_seconds: 0
revision: 091fe723c20c14911e7a9cb285024a4586b6f174
content: 868f27d33c5f97f09cec7fd6cc7010076f3a9a7a9f0e79e69d55dcafa876f13a
environment: local
fingerprint: sha256:6313f669fd1aeb7fa6f67c0d068a69fd595835e2d36fd0014e8a50395f9fe553
criteria: [FLOW-16]
requirements: [REQ-cli-075]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T00:46:08Z
actor:
  - agent: claude-code
    terminal: trlcg
---
**Ran cargo test --locked --test doctor -- --exact doctor_bounds_the_relayed_approvals_list for TC-cli-doctor-relayed-bound: passed (exit 0).**

Recorded as passed in local at revision 091fe723c20c, observed 2026-12-17T00:46:08Z. The raw log stays in the machine-local store.
