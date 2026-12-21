---
kind: evidence
id: 2026-12-21-tc-records-specsync-actor-missing-bcb23b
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
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: c0962c46d6cccd7be374c70a005fea90844f0305baa1fd71f0f71096e8f2c3f1
environment: local-macos-arm64
fingerprint: sha256:313ff1fe8ce040e27e48e8fabe91cd6d70062758b0d06b51938f8307ed882082
criteria: [FLOW-23]
requirements: [REQ-records-008]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:50:36Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_native_step_as_a_person_without_a_specsync_actor_is_refused for TC-records-specsync-actor-missing: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:50:36Z. The raw log stays in the machine-local store.
