---
kind: bug
id: 2026-12-15-verification-commit-ancestry-advisory-missing-from-the-test
aliases: []
title: Verification commit ancestry advisory missing from the test-evidence gate
status: open
classification: requirement-gap
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: [REQ-cli-077]
cases: []
evidence: []
receipts: []
environment: local-macos-arm64
revision: 65bea4ba811f95674bb586d0d815a92db8732730
found_by: unknown agent (hc t1xx) (qwen4-reviewer review of change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements)
session: 2026-12-14-2026-12-14-stage-advance-evidence
actor:
  - terminal: t1xx
related: []
created: 2026-12-15T02:04:13Z
updated: 2026-12-15T02:04:13Z
---
# Verification commit ancestry advisory missing from the test-evidence gate

**What happened:** The REQ-cli-077 evidence gate (src/stage.rs test_coverage) accepts the change's verification.json when passed is true and commit is any non-empty string; a verification naming a commit that is not an ancestor of HEAD - a stale or rebased-away commit - counts as covering the change's requirements with no warning at next or doctor.

Actual: No advisory exists. The gate accepts the commit string exactly as the approved REQ-cli-077 acceptance criterion allows ('a passed verification naming a commit'), and that change's docs.md scoped out further user-facing docs, so the follow-up was filed as a bug rather than added to the approved change (qwen4-reviewer review, medium finding).

**Steps:** Trigger: A session at test whose verification.json names a commit that is not an ancestor of HEAD runs chough next, or chough stage advance test->accept.

**Expected:** next (or doctor) advisories when the verification names a commit that is not an ancestor of HEAD, worded for example 'verification names commit <c>, which is not an ancestor of HEAD', so a reviewer can see the coverage rests on a stale commit.

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-15T02:04:13Z · Reported (qwen4-reviewer review of change stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements) · by unknown agent (hc t1xx)
