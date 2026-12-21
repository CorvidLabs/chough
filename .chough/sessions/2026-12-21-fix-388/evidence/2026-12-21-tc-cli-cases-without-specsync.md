---
kind: evidence
id: 2026-12-21-tc-cli-cases-without-specsync
aliases: []
claim: "Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-cases-without-specsync]
case_digest: [06f60634b3f30da5a9d80e20c00941707589b4934ba3a322c2d528490594fada]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - without_specsync
  - "--"
  - "--exact"
  - a_case_links_no_requirement_only_without_specsync
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: b7c0f0231d66e1d76d9cb05edccfcf0edc3f2bfc
content: 5ad65f0993540fd7524d10e65973793359c1f05e2536954181b403952ac5c2e8
environment: local-macos-arm64
fingerprint: sha256:0c7c49124692efe2537a7f4c3059d543cf641db6ed80f017def07039e1332bf2
criteria: [LIFE-4]
requirements: [REQ-cli-009]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T21:49:37Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test without_specsync -- --exact a_case_links_no_requirement_only_without_specsync for TC-cli-cases-without-specsync: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision b7c0f0231d66, observed 2026-12-21T21:49:37Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_case_links_no_requirement_only_without_specsync stdout ----
- thread 'a_case_links_no_requirement_only_without_specsync' (2358402658) panicked at tests/common/mod.rs:169:9:
- ["cases", "check"] failed: Error: .chough/cases/cli.cases.toml: case TC-cli-plain-check
- Caused by:
-     requirements must not be empty
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.60s
