---
kind: session
id: 2026-12-17-fix-claude-live-ux
aliases: [fix-claude-live-ux]
objective: Polish journal placeholder content, skill status update hint, and done-stage archive follow-up per live dogfood
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-claude-live-ux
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
title: Live dogfood UX polish for journal, skill status, and done archive
summary:
  - Fixed placeholder objective leaking into derived journal post bodies, added an actionable chough skill update hint to chough skill status when files are known-outdated or missing while preserving action=none, and added a finish_archive follow-up hint to stage advance into done. Verified with cargo fmt --check, cargo clippy -D warnings, 138 bin unit tests, and 223 targeted integration tests across cli, doctor, journal, skill_releases, and stages.
---
# Polish journal placeholder content, skill status update hint, and done-stage archive follow-up per live dogfood

## Goal

Polish journal placeholder content, skill status update hint, and done-stage archive follow-up per live dogfood

## Where it stands

- Fixed placeholder objective fallback in src/journal.rs::derived_body and extended tests/journal.rs
- Added chough skill update hint to src/skill.rs::report and added regression test in tests/skill_releases.rs
- Added finish_archive hint to src/stage.rs for done closeout and added regression test in tests/stages.rs
- Added changelog.d/2026-12-17-fix-claude-live-ux.md

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-17T22:28:18Z · start · intent → intent · Polish journal placeholder content, skill status update hint, and done-stage archive follow-up per live dogfood ^t-36dd03
  - revision: ef45704596fdffb76953f58c9dcdf84c5e634171
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:32:54Z · direct-native-write · intent → intent · fix-claude-live-ux's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-d0d09d
  - native_change: fix-claude-live-ux
  - revision: ef45704596fdffb76953f58c9dcdf84c5e634171
  - direct_write:
    - change: fix-claude-live-ux
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:32:54Z · advance · intent → design · Approved native no-spec-change fix-claude-live-ux under antigravity-agent; starting build ^t-c82a21
  - native_change: fix-claude-live-ux
  - revision: ef45704596fdffb76953f58c9dcdf84c5e634171
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:32:54Z · advance · design → plan · Approved native no-spec-change fix-claude-live-ux under antigravity-agent; starting build ^t-5acb87
  - native_change: fix-claude-live-ux
  - revision: ef45704596fdffb76953f58c9dcdf84c5e634171
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:32:54Z · advance · plan → build · Approved native no-spec-change fix-claude-live-ux under antigravity-agent; starting build ^t-a35632
  - native_change: fix-claude-live-ux
  - gate: native:approved
  - revision: ef45704596fdffb76953f58c9dcdf84c5e634171
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:43:29Z · direct-native-write · build → build · fix-claude-live-ux's lifecycle records changed outside Chough: state.json removed, approvals.json removed; state approved → none ^t-143a14
  - native_change: fix-claude-live-ux
  - revision: 0697ab8400070dc467a1f0e11d4f5a3a77c6d081
  - direct_write:
    - change: fix-claude-live-ux
    - files:
      - state.json: removed
      - approvals.json: removed
    - before_state: approved
    - after_state: none
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:43:29Z · advance · build → test · All 3 UX fixes verified and SpecSync change fix-claude-live-ux finalized and archived ^t-ef5593
  - native_change: fix-claude-live-ux
  - gate: native:archived
  - revision: 0697ab8400070dc467a1f0e11d4f5a3a77c6d081
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:43:29Z · advance · test → accept · All 3 UX fixes verified and SpecSync change fix-claude-live-ux finalized and archived ^t-ead1eb
  - native_change: fix-claude-live-ux
  - gate: native:archived
  - revision: 0697ab8400070dc467a1f0e11d4f5a3a77c6d081
  - by: unknown agent (hc t1x6)
- 2026-12-17T22:43:29Z · advance · accept → done · All 3 UX fixes verified and SpecSync change fix-claude-live-ux finalized and archived ^t-e28cfa
  - native_change: fix-claude-live-ux
  - gate: native:archived
  - revision: 0697ab8400070dc467a1f0e11d4f5a3a77c6d081
  - by: unknown agent (hc t1x6)
