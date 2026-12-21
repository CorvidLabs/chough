---
kind: evidence
id: 2026-12-21-tc-cli-attest-key-guards-2d89f9
aliases: []
claim: "Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-attest-key-guards]
case_digest: [86f5138f8f6819688b9666943eb886b8d7986d6efa2d1616f11ef02447df4437]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - attest
  - "--"
  - "--exact"
  - keygen_refuses_an_existing_key_and_a_path_inside_a_repository
exit_code: 0
tests_run: 1
duration_seconds: 2
revision: d91fef42e4c623357397e17b1e18dc2109731a17
content: 3c82f49116912c164894213083a529d5bf777818f09872907a7436fc7e3e5703
environment: local-macos-arm64
fingerprint: sha256:f14881d5e0ba39576f36efcfbc230232a852b59076f0d0fbfd1daa519b1df807
criteria: [LIFE-26]
requirements: [REQ-cli-091]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T22:07:33Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test attest -- --exact keygen_refuses_an_existing_key_and_a_path_inside_a_repository for TC-cli-attest-key-guards: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision d91fef42e4c6, observed 2026-12-21T22:07:33Z. The raw log stays in the machine-local store.
