---
id: stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements
state: verifying
type: feature
base_commit: ac98726d7f2300e6673c682d00268a3f5aa3f432
---

# Stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements

## Intent

stage-advance-test-accept-refuses-when-the-session-holds-no-verification-evidence-for-the-changes-requirements

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- AC1: chough stage advance test->accept refuses (refused:no-test-evidence) when the session records no verification evidence covering the change's linked requirements, with a fix line naming chough cases run / chough evidence add. AC2: with evidence present that covers the linked requirements (verification.json passed:true naming a commit, or recorded evidence rows), the advance behaves exactly as before. AC3: the refusal names which requirements lack coverage. AC4: next's Why: line and the refusal agree — the gate next advertises is the gate the advance enforces; existing tests untouched except pins updated for the new refusal.

## No-spec Rationale

Not applicable
