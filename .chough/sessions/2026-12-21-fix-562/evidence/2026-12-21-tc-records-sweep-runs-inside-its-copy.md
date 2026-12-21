---
kind: evidence
id: 2026-12-21-tc-records-sweep-runs-inside-its-copy
aliases: []
claim: "Ran cargo test --locked --test output_safety -- --exact a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root for TC-records-sweep-runs-inside-its-copy: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 12
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: be807be8ff1e0a10ae1b322e5c60a4f4b8d84a292b6f4d789d9988028611ec0c
environment: local-macos-arm64
fingerprint: sha256:0ecb5b67b8c0154793721e389644d687e69080dea655ad970855bd1e8a265d95
criteria: [LIFE-21]
requirements: [REQ-records-006]
contracts: [specs/records/records.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:27:18Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test output_safety -- --exact a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root for TC-records-sweep-runs-inside-its-copy: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:27:18Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root stdout ----
- thread 'a_swept_command_writes_inside_its_copy_and_never_in_the_crate_root' (2351991137) panicked at tests/output_safety.rs:877:5:
- the swept command wrote sweep-probe-562.key into the crate root: {
-   "address": "HHDMPFJYYDNINQKYGLZ3KCIU4NG4Y767DJNIPLXNQR4QYDEPHZ5U7JAB4Y",
-   "label": "",
-   "version": "corvid-key/v1"
- }
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 8 filtered out; finished in 0.32s
