---
change: chough-doctor-surfaces-recorded-relayed-gate-approvals-as-an-advisory-audit-finding-so-a-reviewer-can-check-their
artifact: context
---

# Context

A relayed gate approval is a human decision an agent recorded on the human's behalf. FLOW-16 requires chough to keep who decided, the exact words, where they were said and which agent recorded it, and to say that this is a recorded claim, not proof. REQ-cli-050 records the relay verbatim with a citation and stamps it `a relayed claim, not authenticated`.

`chough change status`, `chough next` and `chough change ready` already surface a relayed approval beside `approval_valid` (#459, REQ-cli-074). `chough doctor` — the surface a reviewer runs to audit a tree — was the one place that stayed silent: it audits no approval's provenance, so a tree of unverified relayed approvals draws no finding at all.

This change closes that gap with visibility, not enforcement. Chough has no access to the chat sessions a citation names, so no code change can authenticate a human; the honest hardening is to surface the recorded relayed approvals as claims for a reviewer to check. Tracked as bug `2026-12-13-relayed-gate-approvals-are-unauthenticated-and-never-audited`.