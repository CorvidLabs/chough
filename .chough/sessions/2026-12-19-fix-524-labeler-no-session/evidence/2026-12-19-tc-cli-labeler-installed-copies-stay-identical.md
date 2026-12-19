---
kind: evidence
id: 2026-12-19-tc-cli-labeler-installed-copies-stay-identical
aliases: []
claim: "Ran cargo test --locked --test github_labels -- --exact the_template_follows_the_main_stages_and_chough_runs_that_copy for TC-cli-labeler-installed-copies-stay-identical: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-labeler-installed-copies-stay-identical]
case_digest: [3ccbf7833cd7b8e2de2c03ccc9c346321dc3192ea46cbfeae7659075c4a26208]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - github_labels
  - "--"
  - "--exact"
  - the_template_follows_the_main_stages_and_chough_runs_that_copy
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: bd291202013958dfefacda86d36947540b4ff947
content: 30796918a3253f97edf88bb43d2cd41c2140413eab9c51f09ccc4143a3ff476b
environment: local-macos-arm64
fingerprint: sha256:d852568c826b4e9086b1d4b08c07e0807a3f61e9222562cc2c6c9de31a03df1c
criteria: [LIFE-33]
requirements: [REQ-cli-083]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-19T02:10:00Z
actor:
  - terminal: t261
---
**Ran cargo test --locked --test github_labels -- --exact the_template_follows_the_main_stages_and_chough_runs_that_copy for TC-cli-labeler-installed-copies-stay-identical: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision bd2912020139, observed 2026-12-19T02:10:00Z. The raw log stays in the machine-local store.
