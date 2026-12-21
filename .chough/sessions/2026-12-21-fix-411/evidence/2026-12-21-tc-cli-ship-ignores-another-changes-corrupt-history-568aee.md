---
kind: evidence
id: 2026-12-21-tc-cli-ship-ignores-another-changes-corrupt-history-568aee
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-ignores-another-changes-corrupt-history]
case_digest: [042e4ba9c7ccd18baf65fdbb34d0aa869ad9be14e4d5e63fb3dfe0ad3fbd1372]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_runs_when_another_change_was_both_open_and_archived
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 9ab9a7f4ce219feb0b2b67b9a330a74781374a068288c584cc4ccf75b67de8cf
environment: local-macos-arm64
fingerprint: sha256:96261ae8c2725e6dc7ca53df5ecd22c0b011c2c80eea0fccb0b5bc303dee7043
criteria: [LIFE-21, DRIVE-20]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:04:54Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_runs_when_another_change_was_both_open_and_archived for TC-cli-ship-ignores-another-changes-corrupt-history: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:04:54Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- ship_runs_when_another_change_was_both_open_and_archived stdout ----
- thread 'ship_runs_when_another_change_was_both_open_and_archived' (2350183942) panicked at tests/common/mod.rs:169:9:
- ["checkpoint", "--native-change", "a5"] failed: Error: refused:session-not-open: CHOUGH_SESSION names 2026-12-21-fix-411, which is not an open session (no session 2026-12-21-fix-411); run `chough session list` for the open ones; nothing was written
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.36s
