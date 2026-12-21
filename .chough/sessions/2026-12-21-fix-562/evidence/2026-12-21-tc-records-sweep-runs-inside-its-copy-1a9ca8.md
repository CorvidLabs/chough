---
kind: evidence
id: 2026-12-21-tc-records-sweep-runs-inside-its-copy-1a9ca8
aliases: []
claim: "Ran cargo test --locked --test output_safety -- --exact a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root for TC-records-sweep-runs-inside-its-copy: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-records-sweep-runs-inside-its-copy]
case_digest: [5463a646de0c57335fabdcf7e33c48a69fed0a238e637a07aed7b564a0c6191a]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - output_safety
  - "--"
  - "--exact"
  - a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 466dc9945d1d1e0977ae6421fce9def96aba16a78490503b7123fb70a93c3d7d
environment: local-macos-arm64
fingerprint: sha256:ccd030bc05ad6fc23a99834699a59e6ad1c908633768d18b593b92b3c986132b
criteria: [LIFE-21]
requirements: [REQ-records-006]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:27:30Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test output_safety -- --exact a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root for TC-records-sweep-runs-inside-its-copy: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:27:30Z. The raw log stays in the machine-local store.
