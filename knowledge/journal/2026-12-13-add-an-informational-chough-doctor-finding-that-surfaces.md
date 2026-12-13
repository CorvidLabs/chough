---
id: 2026-12-13-add-an-informational-chough-doctor-finding-that-surfaces
title: Add an informational chough doctor finding that surfaces recorded…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-13
time: 2026-12-13T21:34:06Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-13-relay-approval-audit.md
  - .specsync/archive/changes/2026-12-13-chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their/
record: .chough/archive/sessions/2026-12-13-relay-approval-audit.md
actor:
  - terminal: t1vk
---
# Add an informational chough doctor finding that surfaces recorded…

Add an informational chough doctor finding that surfaces recorded relayed gate approvals — relayed claims, not authenticated — so a reviewer can audit their citations; serves FLOW-16. Visibility only: chough has no chat access and cannot authenticate a relay.

Why: 0xLeif decided "Approve the scope of chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their": "approved, proceed" (pi chat 01a26b42-6458-764a-916d-e29f82d19fd6, 2026-12-13 about 20:21 UTC, his typed 'approved, proceed' answering my scope-approval gate for the relay-approval-audit change (new REQ-cli-075,…

Verified: Ran cargo test --locked --test doctor -- --exact doctor_surfaces_a_relayed_gate_approval_as_an_advisory_finding for TC-cli-relay-approvals-doctor-surfaces-them-as-advisory: passed (exit 0, tests run 1).

Read more: [the story](../../.chough/archive/sessions/2026-12-13-relay-approval-audit.md) · [the archived change](../../.specsync/archive/changes/2026-12-13-chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their/)
