---
kind: evidence
id: 2026-12-20-tc-cli-refused-check-restores-tree
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_refused_materialize_commit_restores_the_tree_and_the_index for TC-cli-refused-check-restores-tree: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-refused-check-restores-tree]
case_digest: [ebc58e2af7fb8ceaaedc352ff507d4d27a28832fb31c85d0b744f13e84abe237]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_refused_materialize_commit_restores_the_tree_and_the_index
exit_code: 0
duration_seconds: 1
revision: 5f748b28704da4380b8f452bd45bd6d9a6bddb26
content: 4e8cfe12e8038f6aa60f9efc0bd40f232a394d255eab192f834067d480b5b20a
environment: local
fingerprint: sha256:da5238df32f555e9b523ad7044e8663ce414de538276be01cc284f573fe5c78e
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T04:39:52Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --test change -- --exact a_refused_materialize_commit_restores_the_tree_and_the_index for TC-cli-refused-check-restores-tree: passed (exit 0).**

Recorded as passed in local at revision 5f748b28704d, observed 2026-12-20T04:39:52Z. The raw log stays in the machine-local store.
