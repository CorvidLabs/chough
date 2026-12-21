---
kind: evidence
id: 2026-12-20-tc-cli-doctor-fix-lists-moves
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_fix_lists_every_path_it_moves_or_deletes_before_acting for TC-cli-doctor-fix-lists-moves: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-fix-lists-moves]
case_digest: [da8b447538ef726bbae8b36e3ad84c7b30b6e72c4f959e75ed1af94b1b1f8ca5]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_fix_lists_every_path_it_moves_or_deletes_before_acting
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
fingerprint: sha256:4854aaa1130b0f5adb6d28a102b6bd46bf20529cf5bc9b8d10a1aff3ebb8523e
criteria: [KNOW-24, KNOW-30]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:01:49Z
actor:
  - terminal: t2bb
---
**Ran cargo test --locked --test doctor -- --exact doctor_fix_lists_every_path_it_moves_or_deletes_before_acting for TC-cli-doctor-fix-lists-moves: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:01:49Z. The raw log stays in the machine-local store.
