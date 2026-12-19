---
kind: evidence
id: 2026-12-19-tc-cli-labeler-existing-stage-behavior-unchanged
aliases: []
claim: "Ran cargo test --locked --test github_labels -- --exact the_script_labels_one_main_stage_and_refuses_anything_else for TC-cli-labeler-existing-stage-behavior-unchanged: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-labeler-existing-stage-behavior-unchanged]
case_digest: [d72555230a176fdfe91b35d92e90a5997ea2dbca655d213fd9f95d9517c44e24]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - github_labels
  - "--"
  - "--exact"
  - the_script_labels_one_main_stage_and_refuses_anything_else
exit_code: 0
tests_run: 1
duration_seconds: 1
revision: bd291202013958dfefacda86d36947540b4ff947
content: 30796918a3253f97edf88bb43d2cd41c2140413eab9c51f09ccc4143a3ff476b
environment: local-macos-arm64
fingerprint: sha256:b815124720c6e67eb10856488419638397225b9f59193c571e7494bf5ad28f9a
criteria: [LIFE-33]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T02:09:59Z
actor:
  - terminal: t261
---
**Ran cargo test --locked --test github_labels -- --exact the_script_labels_one_main_stage_and_refuses_anything_else for TC-cli-labeler-existing-stage-behavior-unchanged: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision bd2912020139, observed 2026-12-19T02:09:59Z. The raw log stays in the machine-local store.
