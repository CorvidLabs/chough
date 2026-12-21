---
change: fix-434
artifact: design
---

# Design

- REQ-records-008 (delta): a request for changes at a review gate is `--verdict
  block`, and `--no-native` covers decisions that are neither, with a scope gate's
  "change this first" as the example. REQ-cli-021 already says this and is unchanged.
- `src/checkpoint.rs`: the `--no-native` doc comment, which is its `--help` text, says
  the same and names `--verdict block` for a review gate.
- The skill's `references/lifecycle.md`, and its installed copy in `.agents/skills`,
  stop offering `--no-native` for a block at review.
- Behavior is unchanged: both flags already work as REQ-cli-021 describes.

Rejected: making `--no-native` the rule for a review gate, because it would leave
SpecSync without a review record of the human's block, and REQ-cli-021, the docs and
`chough next` all record it with `--verdict block`.
