---
kind: evidence
id: 2026-12-16-session-new-pointer-flip-red-first-repro
aliases: []
claim: "Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions session_new_warns_and_reports_previous_when_flipping_active_pointer exited 101 with left: Null vs right: String(\"2026-12-16-alpha\") and no stderr warning."
result: failed
evidence_kind: product-test
revision: cd7447192989a3c98c48f2e87825f171c8da8aaf
content: ef3c237c78ad092b739873f8147c706988d3be6e4491b3f1baf66fc0a60da810
environment: local
criteria: [DRIVE-3]
requirements: [REQ-history-006]
contracts: []
limitations: []
observed: 2026-12-16T15:38:31Z
actor:
  - terminal: t1x6
---
**Red-first reproduction before src/sessions.rs fix: cargo test --locked --test sessions session_new_warns_and_reports_previous_when_flipping_active_pointer exited 101 with left: Null vs right: String("2026-12-16-alpha") and no stderr warning.**

Recorded as failed in local at revision cd7447192989, observed 2026-12-16T15:38:31Z.
