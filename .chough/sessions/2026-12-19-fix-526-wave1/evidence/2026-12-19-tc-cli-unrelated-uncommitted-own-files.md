---
kind: evidence
id: 2026-12-19-tc-cli-unrelated-uncommitted-own-files
aliases: []
claim: "Ran cargo test --locked --test change -- --exact change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted for TC-cli-unrelated-uncommitted-own-files: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-unrelated-uncommitted-own-files]
case_digest: [99a79db5aef3b99e0d2dfb539821abb57fccfe794de050ec63787f3431f1a50c]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - change
  - "--"
  - "--exact"
  - change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted
exit_code: 0
duration_seconds: 0
revision: 6cc65eeaa6e86327d136980a74775dbc424b002d
content: c6ce7640c5ae604a6c297d3abe2b284ea427700e65ac39b061a7d2039970efd3
environment: local
fingerprint: sha256:0106b859267085cc5450c5c2e59dcf8680ea0a679955c63cb0aa7d0f5945680a
criteria: [DRIVE-4]
requirements: [REQ-cli-085]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-19T17:54:22Z
actor:
  - terminal: t26g
---
**Ran cargo test --locked --test change -- --exact change_check_runs_specsync_when_only_the_change_s_own_files_are_uncommitted for TC-cli-unrelated-uncommitted-own-files: passed (exit 0).**

Recorded as passed in local at revision 6cc65eeaa6e8, observed 2026-12-19T17:54:22Z. The raw log stays in the machine-local store.
