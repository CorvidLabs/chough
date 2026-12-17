---
change: document-the-self-ship-recovery-path-at-accept
artifact: context
---

# Context

On dogfood repositories with no configured `[[human]]`, a session that already opened
an `--awaiting-human` review gate cannot close it: `chough checkpoint --close-gate` and
`chough change ship --close-gate` resolve `--decided-by` to a configured human and
refuse as `refused:human-identity-unknown`, and `chough change ship` without the relay
refuses as `refused:gate-open`. The self-shipped sessions of PRs #469-#473 recovered by
withdrawing the gate and advancing with a reason; the accept reference did not say so.
