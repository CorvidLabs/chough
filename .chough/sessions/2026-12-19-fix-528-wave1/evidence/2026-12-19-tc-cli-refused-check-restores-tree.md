---
kind: evidence
id: 2026-12-19-tc-cli-refused-check-restores-tree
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
revision: 2d8f647798968ba06fe449a4ad7dce9481ffdfe3
content: 89ab73720a7fd7cdbbed93630d966fa544e295d01e3fac5f70cac2811abfdf30
environment: local
fingerprint: sha256:58b06b1dfe33076e853e149ed1bf66fbfd37235f29fc50e010ae248ab3066107
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:18:18Z
actor:
  - terminal: t26h
---
**Ran cargo test --locked --test change -- --exact a_refused_materialize_commit_restores_the_tree_and_the_index for TC-cli-refused-check-restores-tree: passed (exit 0).**

Recorded as passed in local at revision 2d8f64779896, observed 2026-12-19T18:18:18Z. The raw log stays in the machine-local store.
