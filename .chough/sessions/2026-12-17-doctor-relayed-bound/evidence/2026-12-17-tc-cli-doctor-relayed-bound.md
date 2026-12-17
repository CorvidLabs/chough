---
kind: evidence
id: 2026-12-17-tc-cli-doctor-relayed-bound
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
content: 2393f2be513f2551455dcc6ae72bc2f9db261a358a8b1f8c50dd2f7372de1176
environment: local
fingerprint: sha256:a0cffc3c554aff3a02a8ed2aa908645ecd5c929cbe1a57172ff06dae8cbd8d48
criteria: [FLOW-16]
requirements: [REQ-cli-075]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T00:44:27Z
actor:
  - agent: claude-code
    terminal: trlcg
---
**Ran cargo test --locked --test doctor -- --exact doctor_bounds_the_relayed_approvals_list for TC-cli-doctor-relayed-bound: passed (exit 0).**

Recorded as passed in local at revision 091fe723c20c, observed 2026-12-17T00:44:27Z. The raw log stays in the machine-local store.
