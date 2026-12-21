---
kind: evidence
id: 2026-12-21-tc-cli-ship-checks-the-whole-history-fce6c9
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-checks-the-whole-history]
case_digest: [bfea68e596414a467d4884dc903a45af60f1029df4eeebaabbae5d1ddd968304]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_checks_the_whole_history_and_goes_on_without_a_base
exit_code: 0
tests_run: 1
duration_seconds: 2
revision: 27054d3b1b4ae284f557dacabb7a949bace9540e
content: fd8741c05bc367e7f1ccf2626e8625e5d2b7bc4b861954392e6ca66ea7b1a946
environment: local-macos-arm64
fingerprint: sha256:ec681e87627c0462ec73ffaaa8df4dde66da47a38ffec4bc1b830cb48c66eea7
criteria: [DRIVE-3]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:13:14Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 27054d3b1b4a, observed 2026-12-21T20:13:14Z. The raw log stays in the machine-local store.
