---
kind: evidence
id: 2026-12-20-tc-cli-archive-keeps-evidence
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id for TC-cli-archive-keeps-evidence: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-archive-keeps-evidence]
case_digest: [9866635e3f472974b59e8e6b74a9cf63bcf8fe61e5afb00a8d897f1c7fac3668]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: 2b746f091e843d8826fe4eb51bb007b5199915b0
content: 9ab5f811c21643bebb4f8907c44de0874d77679c1623e2ac7f29217169975b58
environment: local-macos-arm64
fingerprint: sha256:3fb2437e7191b723772d92538727e1c9f59da0db91f46fedab2b990d954c039f
criteria: [KNOW-24]
requirements: [REQ-cli-089]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-20T07:01:43Z
actor:
  - terminal: t2bb
---
**Ran cargo test --locked --test sessions -- --exact an_archive_of_a_session_with_evidence_keeps_every_file_under_archive_sessions_id for TC-cli-archive-keeps-evidence: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 2b746f091e84, observed 2026-12-20T07:01:43Z. The raw log stays in the machine-local store.
