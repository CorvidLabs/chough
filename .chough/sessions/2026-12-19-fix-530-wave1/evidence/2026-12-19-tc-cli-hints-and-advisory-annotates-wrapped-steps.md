---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-annotates-wrapped-steps
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_passed_through_hint_naming_check_ship_and_new_is_annotated_on_stderr for TC-cli-hints-and-advisory-annotates-wrapped-steps: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-annotates-wrapped-steps]
case_digest: [c577a0011c97fb2026a62afe527b2902b165b5fed8ffcdb91ba235cca4bca3c6]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_passed_through_hint_naming_check_ship_and_new_is_annotated_on_stderr
exit_code: 0
duration_seconds: 7
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:396161a459deb6b85a71ed0257ec393a0c5531bcca493281a3cb90eabab2e5d3
criteria: [DRIVE-21]
requirements: [REQ-cli-076]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:23Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test change -- --exact a_passed_through_hint_naming_check_ship_and_new_is_annotated_on_stderr for TC-cli-hints-and-advisory-annotates-wrapped-steps: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:23Z. The raw log stays in the machine-local store.
