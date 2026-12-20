---
kind: evidence
id: 2026-12-20-tc-cli-next-pending-archive-review
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact next_routes_a_pending_archive_move_to_review_before_any_deletion for TC-cli-next-pending-archive-review: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-next-pending-archive-review]
case_digest: [1f5aabccd7813390676eae15a4d1b9f431bbc6c6f0b8b3bd9a26bb3129eefe6d]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - next_routes_a_pending_archive_move_to_review_before_any_deletion
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
fingerprint: sha256:67a0c6628255c28b56a95a2e61001c3626084d48c90269ad013e9d4d10be4bd0
criteria: [KNOW-24, KNOW-30]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:01:51Z
actor:
  - terminal: t2bb
---
**Ran cargo test --locked --test doctor -- --exact next_routes_a_pending_archive_move_to_review_before_any_deletion for TC-cli-next-pending-archive-review: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:01:51Z. The raw log stays in the machine-local store.
