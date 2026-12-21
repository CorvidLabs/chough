---
kind: evidence
id: 2026-12-21-tc-records-specsync-actor-missing-a7fa4f
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-specsync-actor-missing]
case_digest: [27ec9e226d68413c1b6fa2de39427ac026f9567d3e8a68b4689d76d12440cbaf]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_native_step_as_a_person_without_a_specsync_actor_is_refused
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 6a009b50b42387aee6dbc32080d15d219f4870ae
content: 7b2cea52a7c5ffa93d08043806949f63335cef7c56870554ce18ae257fab49f0
environment: local-macos-arm64
fingerprint: sha256:5c740a3bef9345c8235c00a0770bffae2828fcee513841fd8332ee04bbdcd117
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:57:09Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6a009b50b423, observed 2026-12-21T21:57:09Z. The raw log stays in the machine-local store.
