---
kind: evidence
id: 2026-12-17-tc-cli-evidence-underscore-module-a6f6b7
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
revision: 489e32a19b2ceba03ced69d5b16ea5a53bbfc058
content: b2256904db661f6dd1d9b74e915a9d7d07ac5fdb2f9aa5d33836f5d19239eee3
environment: local
fingerprint: sha256:7130f22d2be529635995d3afac0f7c199916e771bcc95a2978057ee21951c175
criteria: [LIFE-5]
requirements: [REQ-cli-005]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T01:12:14Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: passed (exit 0).**

Recorded as passed in local at revision 489e32a19b2c, observed 2026-12-17T01:12:14Z. The raw log stays in the machine-local store.
