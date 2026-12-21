---
kind: evidence
id: 2026-12-21-tc-cli-coordination-guide
aliases: []
claim: "Ran cargo test --locked --test integrations -- --exact the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked for TC-cli-coordination-guide: failed (exit 101, tests run 1)."
result: failed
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
exit_code: 101
tests_run: 1
duration_seconds: 1
revision: 6136703abc1de18202a2ad0bac96492b815bb0b6
content: 882e2891cfa8ebe3f0211f602bdfa8ef864c96efb0da56ecad240bbdd981f66f
environment: local-macos-arm64
fingerprint: sha256:a598033a7ba945e807314aef898c1842077f8a22388000e564715b41504a3f3d
criteria: [LIFE-24]
requirements: [REQ-cli-065]
contracts: [specs/cli/cli.spec.md]
limitations: [inherited environment variables were not recorded]
observed: 2026-12-21T19:22:45Z
actor:
  - agent: claude-code
    terminal: t2gc
---
**Ran cargo test --locked --test integrations -- --exact the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked for TC-cli-coordination-guide: failed (exit 101, tests run 1).**

Recorded as failed in local-macos-arm64 at revision 6136703abc1d, observed 2026-12-21T19:22:45Z. 1 recorded line was redacted. The raw log stays in the machine-local store.

## Key failing lines

- ---- the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked stdout ----
- thread 'the_coordination_guide_covers_the_coordinator_worktrees_review_and_merge_and_is_linked' (2341097822) panicked at tests/integrations.rs:26:54:
- <redacted:home-path>: No such file or directory (os error 2)
- note: run with `RUST_BACKTRACE=1` environment variable to display a backtrace
- test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 0.00s
