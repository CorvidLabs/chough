---
kind: evidence
id: 2026-12-05-tc-cli-release-corpus-identity
aliases: []
claim: "Ran cargo test --locked --test skill_releases -- --exact released_corpus_identity_rejects_tampering_before_cli_invocation for TC-cli-release-corpus-identity: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-release-corpus-identity]
case_digest: [0907fe020f9f87844fe327342567e5ef5bae5704d5a37ba59aac39e619a41bcb]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - skill_releases
  - "--"
  - "--exact"
  - released_corpus_identity_rejects_tampering_before_cli_invocation
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 6784c37a23bdd435781ea8b011c2fef2d71fcdbc
content: a662a2165d881ed9652a0741316ceda1ac5ef7a9b2ccf6ebb62d5bca0a408229
environment: local
fingerprint: sha256:f89911c7d943af0b2b58c4072fe63861897dccf653920702118cd1ac9b4fe45c
criteria: [FLOW-1, LIFE-4]
requirements: [REQ-cli-016]
contracts: [specs/cli/cli.spec.md]
limitations:
  - inherited environment variables were not recorded
  - "recorded on a toolchain that differs from CI: differs: SpecSync 6.4.1 (CI 6.4.0); Fledge 1.8.1 (CI 1.8.0)\\n2026-11-24T00:27:07Z\\nHI: installed 0.8.0, CI pins 0.8.0\\nSpecSync: installed 6.4.1, CI pins 6.4.0\\nFledge: installed 1.8.1, CI pins 1.8.0\\nRust"
observed: 2026-12-05T03:53:05Z
actor:
  - terminal: t14z
---
**Ran cargo test --locked --test skill_releases -- --exact released_corpus_identity_rejects_tampering_before_cli_invocation for TC-cli-release-corpus-identity: passed (exit 0, tests run 1).**

Recorded as passed in local at revision 6784c37a23bd, observed 2026-12-05T03:53:05Z. The raw log stays in the machine-local store.
