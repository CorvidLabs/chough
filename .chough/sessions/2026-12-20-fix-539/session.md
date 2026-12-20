---
kind: session
id: 2026-12-20-fix-539
aliases: [fix-539]
objective: "Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo."
intent_scope: ""
modules: []
stage: intent
stage_status: active
iteration: 1
callers: []
native_change: ""
pr: ""
criteria: []
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Goal

Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo.

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-20T05:13:59Z · start · intent → intent · Fix chough #539: archiving a session must not silently drop evidence/ subdirectories (C1: carry or refuse), the archive step must be atomic and self-recording so unrelated auto-commits cannot half-capture it (C2.1), and doctor --fix must list every file it moves or deletes (C2.3); pre-deletion next-routing says review the pending archive move. Cites issue #539 C1+C2 findings verified in the affected repo. ^t-305c46
  - revision: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
  - by: unknown agent (hc t27g)
