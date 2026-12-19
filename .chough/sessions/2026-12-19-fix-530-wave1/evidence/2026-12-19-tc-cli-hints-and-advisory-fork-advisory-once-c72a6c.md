---
kind: evidence
id: 2026-12-19-tc-cli-hints-and-advisory-fork-advisory-once-c72a6c
aliases: []
claim: "Ran cargo test --locked --test stages -- --exact the_fork_advisory_prints_once_per_session for TC-cli-hints-and-advisory-fork-advisory-once: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-hints-and-advisory-fork-advisory-once]
case_digest: [b679d8cccf401c27494303641450f333f640ce3b031ff871dc460a2ee314d1be]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - stages
  - "--"
  - "--exact"
  - the_fork_advisory_prints_once_per_session
exit_code: 0
duration_seconds: 6
revision: db3e5ec15f5dd6d0351e993b7d09b6a4c1005073
content: 8c86d0a99b30db4464248689ee42cd6ab66ac86a46f49f437ed1b12ab48a27dd
environment: local
fingerprint: sha256:f270043810b2fa1cbfda92408e05c0ab70e2cac446785e5886b67e6094c3539d
criteria: [DISC-1]
requirements: [REQ-cli-078]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T18:29:59Z
actor:
  - terminal: t26k
---
**Ran cargo test --locked --test stages -- --exact the_fork_advisory_prints_once_per_session for TC-cli-hints-and-advisory-fork-advisory-once: passed (exit 0).**

Recorded as passed in local at revision db3e5ec15f5d, observed 2026-12-19T18:29:59Z. The raw log stays in the machine-local store.
