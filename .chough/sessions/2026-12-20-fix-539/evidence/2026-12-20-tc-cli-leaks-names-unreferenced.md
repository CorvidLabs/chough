---
kind: evidence
id: 2026-12-20-tc-cli-leaks-names-unreferenced
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact leaks_names_files_left_unreferenced_under_sessions_by_a_past_archive for TC-cli-leaks-names-unreferenced: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-leaks-names-unreferenced]
case_digest: [ef1b69801659d0595946bba9da2fd0ebb553cc23748394b292bcd21d4a5f60dc]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - leaks_names_files_left_unreferenced_under_sessions_by_a_past_archive
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
fingerprint: sha256:94ac4df5a1907095d580e846b2823d24002a1189241bcfc964676676112f1f63
criteria: [KNOW-24, KNOW-30]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:01:53Z
actor:
  - terminal: t2bb
---
**Ran cargo test --locked --test doctor -- --exact leaks_names_files_left_unreferenced_under_sessions_by_a_past_archive for TC-cli-leaks-names-unreferenced: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:01:53Z. The raw log stays in the machine-local store.
