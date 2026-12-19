---
kind: evidence
id: 2026-12-19-tc-cli-refused-check-keeps-the-agents-work
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-refused-check-keeps-the-agents-work]
case_digest: [45bbb1470fdc8833a3eb5791906cfe8f222693290a8c7b24fe945b674a79e173]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_refused_check_keeps_the_agents_own_uncommitted_work
  - a_refused_check_restores_a_dirty_symlink_as_a_symlink
exit_code: 0
duration_seconds: 0
revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
content: 89ab73720a7fd7cdbbed93630d966fa544e295d01e3fac5f70cac2811abfdf30
environment: local
fingerprint: sha256:70e8df57500e8f54199c4046f9c8ab242a9ebcca49241b0390c417c2a4a0aaf4
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:18:20Z
actor:
  - terminal: t26h
---
**Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).**

Recorded as passed in local at revision 2d8f64779896, observed 2026-12-19T18:18:20Z. The raw log stays in the machine-local store.
