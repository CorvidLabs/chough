---
kind: bug
id: 2026-12-14-affected-paths-cannot-be-amended-after-approval-a-file
aliases: []
title: "affected_paths cannot be amended after approval: a file discovered during build forces send-back plus a fresh human approval even when the delta body is unchanged"
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: chough 0.6.5, the chough repo itself (chough-on-chough dogfood run 3), 2026-12-14
revision: 1afbe877bed54dcaf6bfeef47ac2e2fbcfb3829f
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T03:03:52Z
updated: 2026-12-14T03:03:52Z
---
# affected_paths cannot be amended after approval: a file discovered during build forces send-back plus a fresh human approval even when the delta body is unchanged

**What happened:** During the chough-on-chough run (2026-12-14) the implementation touched tests/ready.rs, which the approved change's affected_paths did not declare; chough change answer affected_paths returned success but did not persist (state is verifying/approved, answers locked), chough change ready kept naming the file, and the only compliant path was specsync change send-back (cancelling the approval) plus re-answer plus a fresh human approval — for a purely additive scope correction with an unchanged delta body

Actual: Silent non-persisting answer; send-back cancels the approval; another human round-trip is required

**Steps:** Trigger: approved change; implementation reveals a needed file outside affected_paths; answer affected_paths; change ready

**Expected:** Either chough change answer persists additive affected_paths amendments on an approved change with a recorded note, or ready names a scoped amendment path that does not cancel the whole approval; the delta digest is unchanged so re-approval should be cheap and explicit, not a full lifecycle round-trip

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T03:03:52Z · Reported (manual report) · by unknown agent (hc t1t7)
