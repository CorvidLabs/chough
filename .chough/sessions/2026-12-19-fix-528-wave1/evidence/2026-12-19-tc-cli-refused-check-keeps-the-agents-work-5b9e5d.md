---
kind: evidence
id: 2026-12-19-tc-cli-refused-check-keeps-the-agents-work-5b9e5d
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
duration_seconds: 1
revision: 4328cf1843e0d6006fb570537be99b96da38445b
content: 92647bb6be457d4a2348a562d34b96f8898f191d17998affc5cd9fcf4fec2a87
environment: local
fingerprint: sha256:349582dbbfa77cc7d99b7b043796678ec5d3f893e476c95f827d3ddbe4e65b9c
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T19:02:34Z
actor:
  - terminal: t26h
---
**Ran cargo test --locked --test change -- --exact a_refused_check_keeps_the_agents_own_uncommitted_work a_refused_check_restores_a_dirty_symlink_as_a_symlink a_refused_check_leaves_an_unreadable_file_alone for TC-cli-refused-check-keeps-the-agents-work: passed (exit 0).**

Recorded as passed in local at revision 4328cf1843e0, observed 2026-12-19T19:02:34Z. The raw log stays in the machine-local store.
