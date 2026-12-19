---
kind: evidence
id: 2026-12-19-tc-cli-materialized-requirements-eof-newline-contract
aliases: []
claim: "Ran cargo test --locked --test native -- --exact the_eof_newline_contract_holds_for_the_specsync_under_test for TC-cli-materialized-requirements-eof-newline-contract: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-materialized-requirements-eof-newline-contract]
case_digest: [ad97fa6fb59db7d78815402ccb7867c0f7aab5c58f8e9ed2c6307a153cc26b19]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - native
  - "--"
  - "--exact"
  - the_eof_newline_contract_holds_for_the_specsync_under_test
exit_code: 0
tests_run: 1
duration_seconds: 6
revision: ccc7f425f6a179cada58d1eb37c9f0c2a4957e66
content: 5db20049279471618e11a4127094ca3c4e012bf57c9ceec13da395ca7ab90591
environment: local-macos-arm64
fingerprint: sha256:668a403dbb28ed266cd250224f8013a0a38f9f0a515104dd24da0436c76d14d8
criteria: [DRIVE-20]
requirements: [REQ-cli-057]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T18:23:54Z
actor:
  - terminal: t26n
---
**Ran cargo test --locked --test native -- --exact the_eof_newline_contract_holds_for_the_specsync_under_test for TC-cli-materialized-requirements-eof-newline-contract: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision ccc7f425f6a1, observed 2026-12-19T18:23:54Z. The raw log stays in the machine-local store.
