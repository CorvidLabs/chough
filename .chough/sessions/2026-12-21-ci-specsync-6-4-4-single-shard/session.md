---
kind: session
id: 2026-12-21-ci-specsync-6-4-4-single-shard
aliases: [ci-specsync-6-4-4-single-shard]
objective: Pin SpecSync 6.4.4 across CI/docs/pins and collapse SpecSync Archive to 1 shard
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: ci-specsync-6-4-4-single-shard
pr: ""
criteria: [FLOW-18]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human:
  - gate: Review ci-specsync-6-4-4-single-shard
    holds: accept
    drives: review
    opened: 2026-12-21T18:29:22Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Pin SpecSync 6.4.4 across CI/docs/pins and collapse SpecSync Archive to 1 shard

## Goal

Pin SpecSync 6.4.4 across CI/docs/pins and collapse SpecSync Archive to 1 shard

## Where it stands

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-21T18:28:11Z · start · intent → intent · Pin SpecSync 6.4.4 across CI/docs/pins and collapse SpecSync Archive to 1 shard ^t-ac2625
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:28:12Z · advance · intent → design ·  ^t-35907b
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:28:12Z · skip · design → plan · CI and version-pin update only; no visual changes ^t-3778c4
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:29:22Z · advance · plan → build · native:approved ^t-6d6272
  - native_change: ci-specsync-6-4-4-single-shard
  - gate: native:approved
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:29:22Z · advance · build → test · native:approved ^t-10047f
  - native_change: ci-specsync-6-4-4-single-shard
  - gate: native:approved
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:29:22Z · advance · test → accept · native:approved ^t-0fd351
  - native_change: ci-specsync-6-4-4-single-shard
  - gate: native:approved
  - revision: 55f866ebe21045a7d3b43c8d2c860e9259ec044c
  - by: unknown agent (hc t2fs)
- 2026-12-21T18:29:22Z · gate-opened · accept → accept · Review ci-specsync-6-4-4-single-shard ^t-2aae66
  - native_change: ci-specsync-6-4-4-single-shard
  - revision: 3772603cc4d3636190f68a17a9d845a2d725a71e
  - holds: accept
  - drives: review
  - by: unknown agent (hc t2fs)
