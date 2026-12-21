---
kind: evidence
id: 2026-12-21-tc-cli-coordination-guide-58d921
aliases: []
claim: "Ran cargo test --locked --test integrations -- --exact the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked for TC-cli-coordination-guide: passed (exit 0, tests run 1)."
result: passed
evidence_kind: product-test
method: automated
track: functional
case: [TC-cli-coordination-guide]
case_digest: [a41eada31ff1a8f98fb750f00671f032fe7145ebd0627aead82ff0e33d8d12a4]
command:
  - cargo
  - test
  - "--locked"
  - "--test"
  - integrations
  - "--"
  - "--exact"
  - the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked
exit_code: 0
tests_run: 1
duration_seconds: 0
revision: 6136703abc1de18202a2ad0bac96492b815bb0b6
content: adb8aba5ad54969e895fcf88aae954eaf12d2139e80d8e874db0d9b0ae294ee0
environment: local-macos-arm64
fingerprint: sha256:ee72545278523759146ba489d014ce41ab9cb67b9d24fa121f307f331803b7c6
criteria: [LIFE-24]
requirements: [REQ-cli-065]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T19:23:26Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test integrations -- --exact the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked for TC-cli-coordination-guide: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 6136703abc1d, observed 2026-12-21T19:23:26Z. The raw log stays in the machine-local store.
