---
kind: evidence
id: 2026-12-16-inbox-fold-red-first-repro
aliases: []
claim: "Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions inbox_fold_ exited 101; inbox_fold_preserves_from_attribution_in_session_and_story failed with left [\"keep the cache\"] vs right [\"from agent-2: keep the cache\"] and inbox_fold_skips_unrecorded_observation_until_recorded failed with empty stderr warning."
result: failed
evidence_kind: product-test
revision: fd3f221d7c9e2681de41f2ddedd7f1db440d443b
content: a156624ca87d8f54d87ea6c0d587ad22c1785f2215a77e1acb8a427f404a5795
environment: local
criteria: [DRIVE-3]
requirements: [REQ-history-009]
contracts: []
limitations: []
observed: 2026-12-16T15:06:09Z
actor:
  - terminal: t1x6
---
**Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions inbox_fold_ exited 101; inbox_fold_preserves_from_attribution_in_session_and_story failed with left ["keep the cache"] vs right ["from agent-2: keep the cache"] and inbox_fold_skips_unrecorded_observation_until_recorded failed with empty stderr warning.**

Recorded as failed in local at revision fd3f221d7c9e, observed 2026-12-16T15:06:09Z.
