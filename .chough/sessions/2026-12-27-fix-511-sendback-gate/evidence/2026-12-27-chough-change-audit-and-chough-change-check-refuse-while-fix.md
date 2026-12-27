---
kind: evidence
id: 2026-12-27-chough-change-audit-and-chough-change-check-refuse-while-fix
aliases: []
claim: chough change audit and chough change check refuse while fix-511 is draft. The audit's path-coverage gate names src/change.rs and tests/change.rs as uncovered because SpecSync's record_owns_path_coverage counts only implementing, verifying, accepted and archived changes (spec-sync src/change/validate_loaded_change.rs), so a draft change owns no coverage even with its paths declared; change check refuses with 'cannot check the change while fix-511 is draft'. fmt, lint, intent, spec, leaks and skill-chough-first pass; both refusals clear when the human's scope approval moves the change out of draft.
result: failed
evidence_kind: structural
revision: cef069531c865b04643baeb4000d98f195466e73
content: 6e1cfba02bc0482836434fcb4dbe19beb421a0a9577fa7c84f5ee4bd0a16c8a6
environment: local-macos-arm64
criteria: [CLI-5]
requirements: []
contracts: []
limitations:
  - red by design while fix-511 is draft; the coverage gate and check require a non-draft native state
observed: 2026-12-27T16:06:02Z
actor:
  - terminal: t2rf
---
**chough change audit and chough change check refuse while fix-511 is draft. The audit's path-coverage gate names src/change.rs and tests/change.rs as uncovered because SpecSync's record_owns_path_coverage counts only implementing, verifying, accepted and archived changes (spec-sync src/change/validate_loaded_change.rs), so a draft change owns no coverage even with its paths declared; change check refuses with 'cannot check the change while fix-511 is draft'. fmt, lint, intent, spec, leaks and skill-chough-first pass; both refusals clear when the human's scope approval moves the change out of draft.**

Recorded as failed in local-macos-arm64 at revision cef069531c86, observed 2026-12-27T16:06:02Z.
