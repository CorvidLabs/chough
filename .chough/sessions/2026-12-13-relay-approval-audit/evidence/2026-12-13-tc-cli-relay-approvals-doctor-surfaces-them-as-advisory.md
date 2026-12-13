---
kind: evidence
id: 2026-12-13-tc-cli-relay-approvals-doctor-surfaces-them-as-advisory
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding for TC-cli-relay-approvals-doctor-surfaces-them-as-advisory: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-relay-approvals-doctor-surfaces-them-as-advisory]
case_digest: [5281389680f3cf83583ad9a233b1eb98710b7d11803393a5e291c9f8751a8eda]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 5ac11a0e7b3c0b2b6ee3af729be5f04b3c28bb10
content: a3a7143715d81e7e3621affca1227bd5611e68f827a025dda1ecb81b45121f27
environment: local
fingerprint: sha256:73e1262c0225a7cf7d2b0f3590a73daea8324d16464559b57159150477315e74
criteria: [FLOW-16]
requirements: [REQ-cli-075]
contracts: [specs/cli/cli.spec.md]
limitations:
  - inherited environment variables were not recorded
  - "recorded on a toolchain that differs from CI: differs: SpecSync 6.4.1 (CI 6.4.0); Fledge 1.8.1 (CI 1.8.0)\\n2026-11-24T00:27:07Z\\nHI: installed 0.8.0, CI pins 0.8.0\\nSpecSync: installed 6.4.1, CI pins 6.4.0\\nFledge: installed 1.8.1, CI pins 1.8.0\\nRust"
observed: 2026-12-13T21:00:06Z
actor:
  - terminal: t1vk
---
**Ran cargo test --locked --test doctor -- --exact doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding for TC-cli-relay-approvals-doctor-surfaces-them-as-advisory: passed (exit 0, tests run 1).**

Recorded as passed in local at revision 5ac11a0e7b3c, observed 2026-12-13T21:00:06Z. The raw log stays in the machine-local store.
