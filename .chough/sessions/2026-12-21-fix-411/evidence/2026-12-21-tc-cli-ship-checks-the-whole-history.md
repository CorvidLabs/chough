---
kind: evidence
id: 2026-12-21-tc-cli-ship-checks-the-whole-history
aliases: []
claim: "Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: failed (exit 101, tests run 1)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-ship-checks-the-whole-history]
case_digest: [bfea68e596414a467d4884dc903a45af60f1029df4eeebaabbae5d1ddd968304]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - ship_checks_the_whole_history_and_goes_on_without_a_base
exit_code: 101
tests_run: 1
duration_seconds: 0
revision: 0af4a3558677be97c447b514f617cdf0820b3564
content: 9ab9a7f4ce219feb0b2b67b9a330a74781374a068288c584cc4ccf75b67de8cf
environment: local-macos-arm64
fingerprint: sha256:3bd97e51c76492ff953665e0206f45acea91bdf4f1bb1d4af328b20ab0e9ddcb
criteria: [DRIVE-3]
requirements: [REQ-cli-059]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T20:04:59Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test change -- --exact ship_checks_the_whole_history_and_goes_on_without_a_base for TC-cli-ship-checks-the-whole-history: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 0af4a3558677, observed 2026-12-21T20:04:59Z. The raw log stays in the machine-local store.

## Key failing lines

- ---- ship_checks_the_whole_history_and_goes_on_without_a_base stdout ----
- thread 'ship_checks_the_whole_history_and_goes_on_without_a_base' (2350184979) panicked at tests/common/mod.rs:169:9:
- ["checkpoint", "--native-change", "a5"] failed: Error: refused:session-not-open: CHOUGH_SESSION names 2026-12-21-fix-411, which is not an open session (no session 2026-12-21-fix-411); run `chough session list` for the open ones; nothing was written
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 65 filtered out; finished in 0.43s
