---
kind: evidence
id: 2026-12-17-tc-cli-doctor-tmp-path-relative
aliases: []
claim: "Ran cargo test --locked --test doctor -- --exact doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders for TC-cli-doctor-tmp-path-relative: passed (exit 0)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-doctor-tmp-path-relative]
case_digest: [7a3027a783da617f3379e661bd8c1384eeedf6a731ff9d52f42067bfd78d42a9]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - doctor
  - "--"
  - "--exact"
  - doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders
exit_code: 0
duration_seconds: 0
revision: 091fe723c20c14911e7a9cb285024a4586b6f174
content: f820a169f2e1a9f3a7c130af542b8b2132d18ce97433e45fc52c5a5c12f90870
environment: local
fingerprint: sha256:2d8bae0a546291028734d0ddc923d1f2f5d1211b51dc94eb27433e589dfdd8cc
criteria: [DRIVE-24]
requirements: [REQ-cli-079]
contracts: [specs/cli/cli.spec.md]
limitations:
  - outcome rests on the exit code and the declared output fragments; the command's own assertions are not inspected
  - inherited environment variables were not recorded
observed: 2026-12-17T01:01:10Z
actor:
  - agent: claude-code
    terminal: trlcg
---
**Ran cargo test --locked --test doctor -- --exact doctor_ephemeral_tmp_path_ignores_project_relative_tmp_folders for TC-cli-doctor-tmp-path-relative: passed (exit 0).**

Recorded as passed in local at revision 091fe723c20c, observed 2026-12-17T01:01:10Z. The raw log stays in the machine-local store.
