---
kind: session
id: 2026-12-21-hi-1-0-0-pin
aliases: [hi-1-0-0-pin]
objective: Pin hi 1.0.0 across CI, docs and tests (was 0.8.0) for chough 1.0.0 (#231)
intent_scope: ""
modules: []
stage: accept
stage_status: active
iteration: 1
callers: []
native_change: hi-1-0-0-pin
pr: ""
criteria: [LIFE-21]
requirements: []
cases: [TC-cli-0110]
design: []
files: []
observations: [2026-12-21-tc-cli-0110]
bugs: []
blockers: []
waiting_on_human:
  - gate: Implementation review of hi-1-0-0-pin
    holds: accept
    drives: review
    opened: 2026-12-21T21:19:49Z
run_consents: []
next: Read scoped intent and native status, then choose the next action within the authorized scope.
---
# Pin hi 1.0.0 across CI, docs and tests (was 0.8.0) for chough 1.0.0 (#231)

## Goal

Pin hi 1.0.0 across CI, docs and tests (was 0.8.0) for chough 1.0.0 (#231)

## Where it stands

## Decisions and why

## What was verified

- [Ran cargo test --locked --test package -- --exact versions_agree_across_readme_agents_ci_and_specsync_config for TC-cli-0110: passed (exit 0, tests run 1).](evidence/2026-12-21-tc-cli-0110.md)

## Open threads

## Timeline

- 2026-12-21T21:17:04Z · start · intent → intent · hi-1-0-0-pin ^t-198907
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:17:04Z · advance · intent → design ·  ^t-ee5fbc
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:17:04Z · skip · design → plan · Toolchain pin only; nothing visual ^t-0c0041
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:18:45Z · direct-native-write · plan → plan · hi-1-0-0-pin's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-f59d72
  - native_change: hi-1-0-0-pin
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - direct_write:
    - change: hi-1-0-0-pin
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: claude-code (hc t2gc)
- 2026-12-21T21:18:45Z · advance · plan → build · native:approved ^t-0f618b
  - native_change: hi-1-0-0-pin
  - gate: native:approved
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:19:34Z · advance · build → test · native:approved ^t-d4d0ba
  - native_change: hi-1-0-0-pin
  - gate: native:approved
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:19:43Z · advance · test → accept · native:verifying ^t-e278c9
  - native_change: hi-1-0-0-pin
  - gate: native:verifying
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - by: claude-code (hc t2gc)
- 2026-12-21T21:19:49Z · gate-opened · accept → accept · Implementation review of hi-1-0-0-pin ^t-7e608b
  - native_change: hi-1-0-0-pin
  - revision: d15296996917fd65dab6240910ab29665aeb37f2
  - holds: accept
  - drives: review
  - by: claude-code (hc t2gc)
