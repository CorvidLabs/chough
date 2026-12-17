---
kind: evidence
id: 2026-12-17-tc-cli-evidence-underscore-module-cdb0b9
aliases: []
claim: "Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-evidence-underscore-module]
case_digest: [364f6a4a8f6924166abbcde74eae66c2429d9a86940ce452a82342772452bcbe]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - cli
  - "--"
  - "--exact"
  - evidence_add_resolves_a_module_folder_spelled_with_underscores
exit_code: 0
duration_seconds: 0
revision: 59e51dec43913ead84bb7e0c059e440368826df4
content: 61f03c149228fbe119775778028c0266c83b85821cd791b80801eb07c581c01a
environment: local
fingerprint: sha256:63b4a849406e3be362d2b3da565d8b894e145c8a2fab3331ce845b2fa4520360
criteria: [LIFE-5]
requirements: [REQ-cli-005]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T01:00:37Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0).**

Recorded as passed in local at revision 59e51dec4391, observed 2026-12-17T01:00:37Z. The raw log stays in the machine-local store.
