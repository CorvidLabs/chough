---
kind: evidence
id: 2026-12-20-tc-cli-refused-check-keeps-the-agents-work
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink a_refused_check_leaves_an_unreadable_file_alone for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-refused-check-keeps-the-agents-work]
case_digest: [dca65e80378dcab849ff23e31d79fd9acf0f1800b5f3d5624db73d07de409ba6]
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
  - a_refused_check_leaves_an_unreadable_file_alone
exit_code: 0
duration_seconds: 0
revision: 5f748b28704da4380b8f452bd45bd6d9a6bddb26
content: 4e8cfe12e8038f6aa60f9efc0bd40f232a394d255eab192f834067d480b5b20a
environment: local
fingerprint: sha256:c4c95e08f457a6fef57fb5ad6d18699b16f66171da026afbfed544cfd323121a
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T04:39:53Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink a_refused_check_leaves_an_unreadable_file_alone for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).**

Recorded as passed in local at revision 5f748b28704d, observed 2026-12-20T04:39:53Z. The raw log stays in the machine-local store.
