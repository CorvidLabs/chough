---
kind: evidence
id: 2026-12-18-tc-cli-stage-lag-in-next
aliases: []
claim: "Ran cargo test --locked --test change -- --exact next_names_a_session_behind_its_native_change for TC-cli-stage-lag-in-next: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-stage-lag-in-next]
case_digest: [dc678e73df9ca91e12bd74e6eef6ac4d1e59a9cb0699bd3e097a34f766800b13]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - next_names_a_session_behind_its_native_change
exit_code: 0
tests_run: 1
duration_seconds: 2
revision: c218ddce7b54f01410af1bca70f9ab806948f24e
content: 56007368634b5b0cd6f3fc522ac311b066e4115e30a4eb97b6c222b68ce6b525
environment: local-linux-x86_64
fingerprint: sha256:9e205d4b25ee401f6dc921709de856e0e9abb61d12c4309b7b22d701a58daf23
criteria: [FLOW-13, FLOW-16]
requirements: [REQ-cli-081]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-18T02:20:01Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test change -- --exact next_names_a_session_behind_its_native_change for TC-cli-stage-lag-in-next: passed (exit 0, tests run 1).**

Recorded as passed in local-linux-x86_64 at revision c218ddce7b54, observed 2026-12-18T02:20:01Z. The raw log stays in the machine-local store.
