---
kind: evidence
id: 2026-12-17-tc-cli-doctor-fix-session-scope
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive for TC-cli-doctor-fix-session-scope: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-fix-session-scope]
case_digest: [f079011c58571e68eacee5ed5d27db0a45e03682347a093dbdf2493894771e36]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_fix_with_session_finishes_only_that_archive
exit_code: 0
duration_seconds: 0
revision: 091fe723c20c14911e7a9cb285024a4586b6f174
content: ec346592ea985952381fa7aeb04653b9edd67136494c34a546c3b787a5d8c837
environment: local
fingerprint: sha256:e58519bb94fa0352affce719921ce845cb6222a1b4d955823d8973a4fa21663a
criteria: [DRIVE-17]
requirements: [REQ-cli-080]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T00:51:26Z
actor:
  - agent: claude-code
    terminal: trlcg
---
**Ran cargo test --locked --test doctor -- --exact doctor_fix_with_session_finishes_only_that_archive for TC-cli-doctor-fix-session-scope: passed (exit 0).**

Recorded as passed in local at revision 091fe723c20c, observed 2026-12-17T00:51:26Z. The raw log stays in the machine-local store.
