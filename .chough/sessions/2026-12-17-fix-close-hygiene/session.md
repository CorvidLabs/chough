---
kind: session
id: 2026-12-17-fix-close-hygiene
aliases: [fix-close-hygiene]
objective: "Cherry-pick 3 reviewed session-close hygiene fixes (#490, withdrawn-gate marking, #489) into a clean PR"
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: fix-close-hygiene
pr: ""
criteria: [FLOW-12, FLOW-13, FLOW-16, FLOW-24]
requirements: []
cases: []
design: []
files:
  - src/library.rs
  - src/session_md.rs
  - src/sessions.rs
  - tests/journal.rs
  - tests/sessions.rs
  - changelog.d/2026-12-17-fix-close-hygiene.md
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
title: "Fix session close hygiene (#489, #490, withdrawn gates)"
summary:
  - "Cherry-picked three session-close hygiene fixes (#490 deferred librarian_index hint, withdrawn-gate marking on session close, and #489 native_change note in close report) with changelog fragment. Verified cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and 125 targeted tests across journal, sessions, and doctor."
---
# Cherry-pick 3 reviewed session-close hygiene fixes (#490, withdrawn-gate marking, #489) into a clean PR

## Goal

Cherry-pick 3 reviewed session-close hygiene fixes (#490, withdrawn-gate marking, #489) into a clean PR

## Where it stands

- Cherry-picked 58afd004 (#490), 58b6435f (withdrawn gates), and 25d27156 (#489); formatted tests; added changelog.d/2026-12-17-fix-close-hygiene.md
- Verified cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and cargo test --locked --test journal --test sessions --test doctor (125 passed, 0 failed)

## Decisions and why

## What was verified

## Open threads

## Timeline

- 2026-12-17T19:03:23Z · start · intent → intent · fix-close-hygiene ^t-29ab70
  - revision: 8fb38fcd3470d3ad67b21eca995972519ca3df16
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:07:24Z · direct-native-write · intent → intent · fix-close-hygiene's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-9a9311
  - native_change: fix-close-hygiene
  - revision: 8fb38fcd3470d3ad67b21eca995972519ca3df16
  - direct_write:
    - change: fix-close-hygiene
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:07:24Z · advance · intent → design ·  ^t-89ebcc
  - native_change: fix-close-hygiene
  - revision: 8fb38fcd3470d3ad67b21eca995972519ca3df16
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:07:24Z · advance · design → plan ·  ^t-5a6228
  - native_change: fix-close-hygiene
  - revision: 8fb38fcd3470d3ad67b21eca995972519ca3df16
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:07:30Z · advance · plan → build · native:approved ^t-d2931c
  - native_change: fix-close-hygiene
  - gate: native:approved
  - revision: 8fb38fcd3470d3ad67b21eca995972519ca3df16
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:08:13Z · advance · build → test · native:approved ^t-75e73c
  - native_change: fix-close-hygiene
  - gate: native:approved
  - revision: 071a82115b312b64d24a3550feb728ac7d9b0eea
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:09:33Z · gate-opened · test → test · Review fix-close-hygiene implementation ^t-e75503
  - native_change: fix-close-hygiene
  - revision: 071a82115b312b64d24a3550feb728ac7d9b0eea
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:09:34Z · advance · test → accept · native:approved ^t-3c5e9d
  - native_change: fix-close-hygiene
  - gate: native:approved
  - revision: 071a82115b312b64d24a3550feb728ac7d9b0eea
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:10:36Z · gate-closed · accept → accept · Review fix-close-hygiene implementation ^t-ac202a
  - native_change: fix-close-hygiene
  - revision: a39cee94cad9a33bcc080298a1e0acc4f3e61bec
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:12:51Z · direct-native-write · accept → accept · fix-close-hygiene's lifecycle records changed outside Chough: review.json added, review-attempts.json added; state stays verifying ^t-7c047c
  - native_change: fix-close-hygiene
  - revision: 61da1657ccac6e554f2b61610cf268b2cb15f10a
  - direct_write:
    - change: fix-close-hygiene
    - files:
      - review.json: added
      - review-attempts.json: added
    - before_state: verifying
    - after_state: verifying
  - by: unknown agent (hc t1x6)
- 2026-12-17T19:12:51Z · advance · accept → done · native:archived ^t-322a11
  - native_change: fix-close-hygiene
  - gate: native:archived
  - revision: 61da1657ccac6e554f2b61610cf268b2cb15f10a
  - by: unknown agent (hc t1x6)
