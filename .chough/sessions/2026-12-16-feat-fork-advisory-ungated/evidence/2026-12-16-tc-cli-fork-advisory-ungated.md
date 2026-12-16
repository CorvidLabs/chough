---
kind: evidence
id: 2026-12-16-tc-cli-fork-advisory-ungated
aliases: []
claim: "Ran cargo test --locked --test stages -- --exact ungated_plan_surfaces_fork_seam_and_worker_report_advisory for TC-cli-fork-advisory-ungated: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-fork-advisory-ungated]
case_digest: [074b3c56a6a155c65849f343e76a364b1edc26c1800378130fa83b92f5c13d8a]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - stages
  - "--"
  - "--exact"
  - ungated_plan_surfaces_fork_seam_and_worker_report_advisory
exit_code: 0
duration_seconds: 0
revision: 091fe723c20c14911e7a9cb285024a4586b6f174
content: 6514c4ab63e06e0dcf9dcc36d432d62828725e02f9ac31b7884bf43e6287f830
environment: local
fingerprint: sha256:bb0bb3dc8557bca670448076d07d69b15c40afce9e62d1c4c71a5e29c3797647
criteria: [DISC-1]
requirements: [REQ-cli-078]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-16T19:11:57Z
actor:
  - terminal: t1x6
---
**Ran cargo test --locked --test stages -- --exact ungated_plan_surfaces_fork_seam_and_worker_report_advisory for TC-cli-fork-advisory-ungated: passed (exit 0).**

Recorded as passed in local at revision 091fe723c20c, observed 2026-12-16T19:11:57Z. The raw log stays in the machine-local store.
