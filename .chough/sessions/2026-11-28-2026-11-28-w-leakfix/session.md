---
kind: session
id: 2026-11-28-2026-11-28-w-leakfix
aliases: [2026-11-28-w-leakfix]
objective: "leak-guard fix: host-name findings on repo-relative source paths that the ownership check itself requires; the in_path clause flags relative paths — scope it to absolute machine paths; recorded ruling: the project's own name in its own repo is not a host leak (bug 2026-11-22-leak-guard-flags..., second manifestation 2026-11-26)"
intent_scope: ""
modules: [core]
stage: plan
stage_status: active
iteration: 1
callers: []
native_change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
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
# leak-guard fix: host-name findings on repo-relative source paths that the ownership check itself requires; the in_path clause flags relative paths — scope it to absolute machine paths; recorded ruling: the project's own name in its own repo is not a host leak (bug 2026-11-22-leak-guard-flags..., second manifestation 2026-11-26)

## Goal

leak-guard fix: host-name findings on repo-relative source paths that the ownership check itself requires; the in_path clause flags relative paths — scope it to absolute machine paths; recorded ruling: the project's own name in its own repo is not a host leak (bug 2026-11-22-leak-guard-flags..., second manifestation 2026-11-26)

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-11-28T13:57:13Z · start · intent → intent · leak-guard fix: host-name findings on repo-relative source paths that the ownership check itself requires; the in_path clause flags relative paths — scope it to absolute machine paths; recorded ruling: the project's own name in its own repo is not a host leak (bug 2026-11-22-leak-guard-flags..., second manifestation 2026-11-26) ^t-70c5de
  - revision: 050e2c35b5f4f1f7c16d45e66ca697597803fb80
  - by: unknown agent (hc t14z)
- 2026-11-28T14:01:00Z · advance · intent → design · worker dispatched ^t-f4c26f
  - native_change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
  - revision: 48a06cb66436af3a306e2f867a17186015b8c8f5
  - by: unknown agent (hc t14z)
- 2026-11-28T14:01:00Z · advance · design → plan · worker dispatched ^t-dcda7d
  - native_change: leak-guard-repo-relative-paths-flagged-as-host-name-leaks
  - revision: 48a06cb66436af3a306e2f867a17186015b8c8f5
  - by: unknown agent (hc t14z)
