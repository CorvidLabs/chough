---
kind: evidence
id: 2026-12-21-tc-cli-coordination-guide-f56f30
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
revision: 14bad7e86435c259c9dff101ddc84bbd3a971b58
content: 1e932ec44c665c5d36e8f78142fc87c71eb65ca04d5d577c4b6f50ba9e7d3d77
environment: local-macos-arm64
fingerprint: sha256:98b52da3b22e0f7b0d24f923f3cce8734b1882ad26e55df64ded5befd53e71a6
criteria: [LIFE-24]
requirements: [REQ-cli-065]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T19:48:03Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test integrations -- --exact the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked for TC-cli-coordination-guide: passed (exit 0, tests run 1).**

Recorded as passed in local-macos-arm64 at revision 14bad7e86435, observed 2026-12-21T19:48:03Z. The raw log stays in the machine-local store.
