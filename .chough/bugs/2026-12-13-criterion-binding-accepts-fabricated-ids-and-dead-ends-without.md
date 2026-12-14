---
kind: bug
id: 2026-12-13-criterion-binding-accepts-fabricated-ids-and-dead-ends-without
aliases: []
title: criterion binding accepts fabricated IDs and dead-ends without HI
status: wont-fix
classification: unclassified
scope: in-scope
impact: "Moderate: the guarantee that work starts from human intent in HI is not enforced, so a session can claim to cover criteria that were never captured and onboarding pushes agents toward fabricating the reference. Weaker than the approval-fabrication bug because criteria are tracking references rather than merge gates, but it erodes the same intent-traceability the tool exists for."
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
fixture: a fresh git repo with chough init and no hi/ criteria files
environment: reproduced on macOS arm64 in a fresh temp repo; applies to any platform and to any repo without HI criteria
revision: b5363697ff367db5d7b3dd2cf627218764dbb3fc
found_by: unknown agent (hc t1vk) (manual report)
session: 2026-12-13-audit-team-adoption
actor:
  - terminal: t1vk
related: []
created: 2026-12-13T18:02:53Z
updated: 2026-12-14T01:00:06Z
---
# criterion binding accepts fabricated IDs and dead-ends without HI

**What happened:** chough checkpoint --criterion accepts any well-formed ID without checking it exists in HI; in a repo with no hi/ criteria, chough next still tells a fresh agent to bind criteria, with no other path forward. A demonstrated FABRICATED-999 bound with no refusal.

Actual: valid_criterion_id (src/records.rs:297) is a format check only, the hi_criterion_id pattern or a generic valid name, and no code reads hi/ to confirm a bound criterion exists. src/stage.rs:1423 makes chough next say: reference the criteria with chough checkpoint --criterion <id>, whenever the intent stage has no criteria and the session is fresh, with no branch for the case that HI defines none. So a zero-context agent in a repo without HI is told to bind criteria that do not exist, and chough accepts an invention.

**Steps:** Trigger: In a fresh repo where hi check reports 0 criteria, run chough next, then chough checkpoint --criterion FABRICATED-999; or in any repo bind a criterion ID that is not present in hi/.
1. mktemp -d, git init, then chough init --objective x
2. hi check (reports 0 criteria), then chough next (tells you to bind a criterion)
3. chough checkpoint --criterion FABRICATED-999 (accepted; chough status shows it bound)

**Expected:** Criterion binding traceably references real human intent: either the ID is validated against hi/ (unknown IDs refused or warned), or a repo without HI criteria gets guidance to capture intent first or an explicit criteria-free path.

**Why it matters:** Moderate: the guarantee that work starts from human intent in HI is not enforced, so a session can claim to cover criteria that were never captured and onboarding pushes agents toward fabricating the reference. Weaker than the approval-fabrication bug because criteria are tracking references rather than merge gates, but it erodes the same intent-traceability the tool exists for.

**Fix:** Not fixed yet.

## Log

- 2026-12-13T18:02:53Z · Reported (manual report) · by unknown agent (hc t1vk)
- 2026-12-13T18:23:56Z · Verification (2026-12-13, team-adoption audit): two results. First, fabrication confirmed — in a fresh repo where hi check reports 0 criteria, chough checkpoint --criterion FABRICATED-999 bound with no refusal; valid_criterion_id (records.rs:297) is a format check only. Second, the dead-end framing in this bug is an overstatement — chough stage advance from intent succeeds with no criterion bound (exit 0, intent to design), so the onboarding issue is misleading soft guidance, not a hard block. The core defect stands: criterion IDs are not validated against HI, so a session can claim criteria that were never captured. · by unknown agent (hc t1vk)
- 2026-12-14T01:00:06Z · status: open -> wont-fix. Retracted as a false positive after tracing the contract: hi 0.8.0's Id::parse is deliberately format-only (accepts any ALPHA-numeric-dash-dash id such as FABRICATED-999) and chough's src/records.rs:271 mirrors hi's parse so the DRIVE-1 floor holds - chough MUST accept what hi accepts, including ids a human would call fabricated; the fabricated-id guard lives at the human layer (Leif reads what he is shown and cites), not in the id parser. tests/ids.rs pins this exact contract. Verified by reading hi 0.8.0 source and chough records.rs; no behavior change needed. Analysis by the GLM orchestrator seat, 2026-12-14. · by unknown agent (hc t1t7)
