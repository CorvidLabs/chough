---
kind: evidence
id: 2026-12-17-tc-cli-several-open-sessions-hint
aliases: []
claim: "Ran cargo test --locked --test sessions -- --exact several_open_sessions_without_a_pointer_name_every_way_on for TC-cli-several-open-sessions-hint: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-several-open-sessions-hint]
case_digest: [bce815679dcb48bf7ce843e2c8a047cc3afe0b2984c0dda397a8eb0770000286]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - sessions
  - "--"
  - "--exact"
  - several_open_sessions_without_a_pointer_name_every_way_on
exit_code: 0
duration_seconds: 0
revision: b0247a528544fce83ff94837b4ad64366db85e8a
content: ef37d7277260f4ae7676b6b5c29013e68519686a1b11e74c90bf5bdc96093678
environment: local
fingerprint: sha256:a7281135d128ff7fe51ac2cfd176c653a99439d7f6c7fa6a79b8e65751da90a6
criteria: [DRIVE-3]
requirements: [REQ-cli-037]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T01:03:04Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test sessions -- --exact several_open_sessions_without_a_pointer_name_every_way_on for TC-cli-several-open-sessions-hint: passed (exit 0).**

Recorded as passed in local at revision b0247a528544, observed 2026-12-17T01:03:04Z. The raw log stays in the machine-local store.
