---
kind: session
id: 2026-12-17-doctor-relayed-bound
aliases: [doctor-relayed-bound]
objective: "Bound the relayed_approvals doctor finding so chough doctor stays compact: exact total count, a newest-N list, open sessions first"
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: bound-the-relayed-approvals-doctor-finding
pr: ""
criteria: [FLOW-16]
requirements: []
cases: [TC-cli-doctor-relayed-bound]
design: []
files: []
observations:
  - 2026-12-17-tc-cli-doctor-relayed-bound
  - 2026-12-17-tc-cli-doctor-relayed-bound-8cc697
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of bound-the-relayed-approvals-doctor-finding
    holds: accept
    drives: review
    opened: 2026-12-17T00:46:09Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Bound the relayed_approvals doctor list
summary:
  - "chough doctor's relayed_approvals finding keeps the exact count but lists at most 10 approvals, open sessions first, archived newest first, with omitted when cut; doctor output on a branch fell from 72,876 to 3,710 bytes. Verified: new red-first test, doctor 37/37, case TC-cli-doctor-relayed-bound passed."
---
# Bound the relayed_approvals doctor finding so chough doctor stays compact: exact total count, a newest-N list, open sessions first

## Goal

Bound the relayed_approvals doctor finding so chough doctor stays compact: exact total count, a newest-N list, open sessions first

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test doctor -- --exact doctor_bounds_the_relayed_approvals_list for TC-cli-doctor-relayed-bound: passed (exit 0).](evidence/2026-12-17-tc-cli-doctor-relayed-bound.md)
- [Ran cargo test --locked --test doctor -- --exact doctor_bounds_the_relayed_approvals_list for TC-cli-doctor-relayed-bound: passed (exit 0).](evidence/2026-12-17-tc-cli-doctor-relayed-bound-8cc697.md)

## Open threads

## Timeline

- 2026-12-17T00:39:30Z · start · intent → intent · Bound the relayed_approvals doctor finding so chough doctor stays compact: exact total count, a newest-N list, open sessions first ^t-9e3190
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code
- 2026-12-17T00:40:25Z · advance · intent → design · Intent held by FLOW-16 and REQ-cli-075; the request is a bounded output, no new intent ^t-571887
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:40:25Z · skip · design → plan · CLI JSON output only; no visuals or interactions ^t-b1bedd
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:41:36Z · advance · plan → build · native:approved ^t-ed8680
  - native_change: bound-the-relayed-approvals-doctor-finding
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:44:24Z · advance · build → test · native:approved ^t-6910e9
  - native_change: bound-the-relayed-approvals-doctor-finding
  - gate: native:approved
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:46:09Z · advance · test → accept · native:verifying ^t-6d0e0f
  - native_change: bound-the-relayed-approvals-doctor-finding
  - gate: native:verifying
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - by: claude-code (hc trlcg)
- 2026-12-17T00:46:09Z · gate-opened · accept → accept · Implementation review of bound-the-relayed-approvals-doctor-finding ^t-e2ff1f
  - native_change: bound-the-relayed-approvals-doctor-finding
  - revision: 091fe723c20c14911e7a9cb285024a4586b6f174
  - holds: accept
  - drives: review
  - by: claude-code (hc trlcg)
