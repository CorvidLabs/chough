---
kind: session
id: 2026-12-17-fix-485
aliases: [fix-485]
objective: Decouple CI product and verification jobs from archive-gate so PR reviewers see test results at accept while keeping Archive as a standalone merge gate (#485)
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-485
pr: ""
criteria: [LIFE-6, LIFE-7]
requirements: []
cases: [TC-cli-0110]
design: []
files: []
observations: [2026-12-17-tc-cli-0110]
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: Decouple CI product and check jobs from archive-gate
summary:
  - "Decoupled Product, MSRV, Fledge / HI / SpecSync, Host matrix self-test, and CI gate fixtures from needs: archive-gate in .github/workflows/ci.yml while keeping Archive standalone and SpecSync Archive shards gated on it (#485). Updated tests/package.rs, docs/ci.md, TC-cli-0110, and changelog.d. Verified YAML syntax, package (38), docs (23), linux_image (5), flake-window (27), fmt, lint, and TC-cli-0110."
---
# Decouple CI product and verification jobs from archive-gate so PR reviewers see test results at accept while keeping Archive as a standalone merge gate (#485)

## Goal

Decouple CI product and verification jobs from archive-gate so PR reviewers see test results at accept while keeping Archive as a standalone merge gate (#485)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test package -- --exact versions_agree_across_readme_agents_ci_and_specsync_config for TC-cli-0110: passed (exit 0, tests run 1).](evidence/2026-12-17-tc-cli-0110.md)

## Open threads

## Timeline

- 2026-12-17T04:28:59Z · start · intent → intent · Decouple CI product and verification jobs from archive-gate so PR reviewers see test results at accept while keeping Archive as a standalone merge gate (#485) ^t-bd9a7a
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:28:59Z · advance · intent → design · Intent held by LIFE-6, LIFE-7, and Leif's Option 1 direction on issue #485 ^t-a87868
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:28:59Z · skip · design → plan · CI workflow config, package test, and CI docs only; no visuals or interactions ^t-17dff1
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:30:54Z · direct-native-write · plan → plan · fix-485's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-5425f8
  - native_change: fix-485
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - direct_write:
    - change: fix-485
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:30:54Z · advance · plan → build · native:approved ^t-cf53dd
  - native_change: fix-485
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:32:47Z · advance · build → test · native:approved ^t-31b271
  - native_change: fix-485
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:33:25Z · advance · test → accept · native:approved ^t-a39c0e
  - native_change: fix-485
  - gate: native:approved
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:33:35Z · gate-opened · accept → accept · Implementation review of fix-485 ^t-9aaf99
  - native_change: fix-485
  - revision: 651a6792c21af334440d339e3080608fcd542cbd
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:34:30Z · gate-closed · accept → accept · Implementation review of fix-485 ^t-e6ca97
  - native_change: fix-485
  - revision: 18e3d6bbe37fe2a9867b269ae9fdfcfa94a9ee5a
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:36:20Z · direct-native-write · accept → accept · fix-485's lifecycle records changed outside Chough: review.json added, review-attempts.json added; state stays verifying ^t-f88eac
  - native_change: fix-485
  - revision: 7f9d7f3a8df786c98e96a640a058eb61840ee2d9
  - direct_write:
    - change: fix-485
    - files:
      - review.json: added
      - review-attempts.json: added
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-17T04:36:20Z · advance · accept → done · native:archived ^t-cea44d
  - native_change: fix-485
  - gate: native:archived
  - revision: 7f9d7f3a8df786c98e96a640a058eb61840ee2d9
  - by: unknown agent (hc t1x6)
