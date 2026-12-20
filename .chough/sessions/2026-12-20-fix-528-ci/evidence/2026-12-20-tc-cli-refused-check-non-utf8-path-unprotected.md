---
kind: evidence
id: 2026-12-20-tc-cli-refused-check-non-utf8-path-unprotected
aliases: []
claim: "Ran cargo test --locked --test change -- --exact a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected for TC-cli-refused-check-non-utf8-path-unprotected: failed (exit 0)."
result: failed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-refused-check-non-utf8-path-unprotected]
case_digest: [bf177c56cd1bc541f45eb058587986ebb1b336ac88207e2e8b3295badc7ac0fc]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected
exit_code: 0
duration_seconds: 0
revision: c8a94b3527b3c6e89dc73ee2551d723052999b51
content: e636bb80084c08759b75483d56741100fa53d2bd85f7be2dac15dc4aa4134c16
environment: local
fingerprint: sha256:813cc96af0ddc583d10c80a2a8207aa2d9c60faa88b9e05b83bb2c91a11259a2
criteria: [FLOW-14]
requirements: [REQ-cli-084]
contracts: [specs/cli/cli.spec.md]
limitations:
  - "expected output missing: \"test a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected ... ok\", \"test result: ok. 1 passed\""
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-20T03:39:15Z
actor:
  - terminal: t29c
---
**Ran cargo test --locked --test change -- --exact a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected for TC-cli-refused-check-non-utf8-path-unprotected: failed (exit 0).**

Recorded as failed in local at revision c8a94b3527b3, observed 2026-12-20T03:39:15Z. The raw log stays in the machine-local store.

## Why it failed

- The expected output was missing: "test a_refused_check_in_a_repository_with_a_non_utf8_path_says_it_is_unprotected ... ok", "test result: ok. 1 passed".

## Key failing lines

-     Finished `test` profile [unoptimized + debuginfo] target(s) in 0.04s
-      Running tests/change.rs (target/debug/build/chough/013e65246f84570c/out/change-013e65246f84570c)
