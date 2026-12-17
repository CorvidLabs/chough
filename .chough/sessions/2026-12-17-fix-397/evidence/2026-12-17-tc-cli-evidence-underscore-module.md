---
kind: evidence
id: 2026-12-17-tc-cli-evidence-underscore-module
aliases: []
claim: "Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: failed (exit 101)."
result: failed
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
exit_code: 101
duration_seconds: 0
revision: 59e51dec43913ead84bb7e0c059e440368826df4
content: 61f03c149228fbe119775778028c0266c83b85821cd791b80801eb07c581c01a
environment: local
fingerprint: sha256:f91a5e6173e22191f546747ba25ad54cc29d7af467c6a8a36ad10e67290fc7ae
criteria: [LIFE-5]
requirements: [REQ-cli-005]
contracts: [specs/cli/cli.spec.md]
limitations:
  - "expected output missing: \"test evidence_add_resolves_a_module_folder_spelled_with_underscores ... ok\", \"test result: ok. 1 passed\""
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T00:59:52Z
actor:
  - agent: claude-code
---
**Ran cargo test --locked --test cli -- --exact evidence_add_resolves_a_module_folder_spelled_with_underscores for TC-cli-evidence-underscore-module: failed (exit 101).**

Recorded as failed in local at revision 59e51dec4391, observed 2026-12-17T00:59:52Z. The raw log stays in the machine-local store.

## Why it failed

- The expected output was missing: "test evidence_add_resolves_a_module_folder_spelled_with_underscores ... ok", "test result: ok. 1 passed".

## Key failing lines

-     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.24s
-      Running tests/cli.rs (target/debug/deps/cli-19f945e681486cd1)
- error: test failed, to rerun pass `--test cli`
