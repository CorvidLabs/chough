---
kind: session
id: 2026-12-14-newcomer-output-clarity
aliases: [newcomer-output-clarity]
objective: "Make chough's own output teach the lifecycle to any newcomer agent (gemini-4-neon stranger-lens proposals, verified against chough 0.6.5 source): stage-aware Run:/Next: lines at intent/design/build, a stderr Next: line on chough change new/answer passthrough, ready fix-line rewrites that name the chough wrapper for human decisions vs the agent's own actor for self-driven steps, and a missing-delta finding that names the exact delta file path and heading grammar. Leif's program direction (pi chat 01a26abf, 2026-12-14 ~21:15): 'Continue working with Gemini and making Chough amazing for any agent you throw it at, Bonsai, Qwen, or GLM locally... use Gemini as your advice.' Leif also ruled raw approve trusting --actor is by design; these changes are output-only guidance."
intent_scope: ""
modules: []
stage: done
stage_status: active
iteration: 1
callers: []
native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
pr: ""
criteria: [CLI-1, CLI-2, CLI-3, CLI-4]
requirements: []
cases: []
design: []
files:
  - src/stage.rs
  - src/change.rs
  - src/ready.rs
  - src/validate.rs
  - src/checkpoint.rs
  - tests/next.rs
  - tests/change.rs
  - tests/ready.rs
  - tests/stages.rs
  - tests/optional.rs
  - .chough/cases/cli.newcomer-output-clarity.cases.toml
  - changelog.d/2026-12-14-chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix.md
  - tests/humans.rs
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Make chough's own output teach the lifecycle to any newcomer agent (gemini-4-neon stranger-lens proposals, verified against chough 0.6.5 source): stage-aware Run:/Next: lines at intent/design/build, a stderr Next: line on chough change new/answer passthrough, ready fix-line rewrites that name the chough wrapper for human decisions vs the agent's own actor for self-driven steps, and a missing-delta finding that names the exact delta file path and heading grammar. Leif's program direction (pi chat 01a26abf, 2026-12-14 ~21:15): 'Continue working with Gemini and making Chough amazing for any agent you throw it at, Bonsai, Qwen, or GLM locally... use Gemini as your advice.' Leif also ruled raw approve trusting --actor is by design; these changes are output-only guidance.

## Goal

Make chough's own output teach the lifecycle to any newcomer agent (gemini-4-neon stranger-lens proposals, verified against chough 0.6.5 source): stage-aware Run:/Next: lines at intent/design/build, a stderr Next: line on chough change new/answer passthrough, ready fix-line rewrites that name the chough wrapper for human decisions vs the agent's own actor for self-driven steps, and a missing-delta finding that names the exact delta file path and heading grammar. Leif's program direction (pi chat 01a26abf, 2026-12-14 ~21:15): 'Continue working with Gemini and making Chough amazing for any agent you throw it at, Bonsai, Qwen, or GLM locally... use Gemini as your advice.' Leif also ruled raw approve trusting --actor is by design; these changes are output-only guidance.

## Where it stands

## Decisions and why

- leif decided "Newcomer-output-clarity scope approval (gemini-proposed, program direction 'making chough amazing for any agent'): stage-aware Run: lines at intent/design/build; stderr Next: lines on change new/answer (stdout unchanged); ready fix lines naming the human wrapper vs self-driven actor; missing-delta finding with exact path + heading grammar; no raw specsync change new in chough output. Output-only, ~60-80 LOC + snapshot tests.": "yes" (pi chat session 01a26abf-ffc9-7183-8cd3-baf23b3f5b45, 2026-12-14 ~21:20 local — Leif's 'yes' replying to my scope-gate ask for the newcomer-output-clarity change (stage-aware Run lines, passthrough stderr Next lines, wrapper-naming ready fix lines, missing-delta finding; output-only ~60-80 LOC). Recorded by the GLM orchestrator seat. Execution plan stated in the same message: qwen4-worker implements red-first, GLM second-family review, gemini stranger-lens check.); recorded by pi agent (GLM-5.3-Flash orchestrator seat, newcomer-output-clarity); a relayed claim, not authenticated; ran specsync change approve chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix as 0xLeif
- leif decided "Scope approval (round 2) for chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix — extended AC4 (raw specsync status/check sites), send-back re-scope": "yes" (pi chat (this session), message 'Merge 464, yes, and ship 1175' — the 'yes' answered the clarity round-2 scope ask, 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change approve chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix as 0xLeif
- leif decided "Implementation review of chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix": "ship clarity and merge 1176" (pi chat (this session), message 'ship clarity and merge 1176', 2026-12-14); recorded by GLM-5.3-Flash orchestrator (pi, omlx); a relayed claim, not authenticated; ran specsync change review chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix as 0xLeif with verdict pass

## What was verified

## Open threads

## Timeline

- 2026-12-14T04:08:55Z · start · intent → intent · Make chough's own output teach the lifecycle to any newcomer agent (gemini-4-neon stranger-lens proposals, verified against chough 0.6.5 source): stage-aware Run:/Next: lines at intent/design/build, a stderr Next: line on chough change new/answer passthrough, ready fix-line rewrites that name the chough wrapper for human decisions vs the agent's own actor for self-driven steps, and a missing-delta finding that names the exact delta file path and heading grammar. Leif's program direction (pi chat 01a26abf, 2026-12-14 ~21:15): 'Continue working with Gemini and making Chough amazing for any agent you throw it at, Bonsai, Qwen, or GLM locally... use Gemini as your advice.' Leif also ruled raw approve trusting --actor is by design; these changes are output-only guidance. ^t-1af347
  - revision: cea123b9286ff5db3b2390061c76f34f3263797e
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:09:42Z · gate-opened · intent → intent · Newcomer-output-clarity scope approval (gemini-proposed, program direction 'making chough amazing for any agent'): stage-aware Run: lines at intent/design/build; stderr Next: lines on change new/answer (stdout unchanged); ready fix lines naming the human wrapper vs self-driven actor; missing-delta finding with exact path + heading grammar; no raw specsync change new in chough output. Output-only, ~60-80 LOC + snapshot tests. ^t-39f180
  - revision: 38c2b58cd1b5716d2f27fd45fe54081be0be0730
  - holds: intent
  - drives: approve
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:11:33Z · gate-closed · intent → intent · Newcomer-output-clarity scope approval (gemini-proposed, program direction 'making chough amazing for any agent'): stage-aware Run: lines at intent/design/build; stderr Next: lines on change new/answer (stdout unchanged); ready fix lines naming the human wrapper vs self-driven actor; missing-delta finding with exact path + heading grammar; no raw specsync change new in chough output. Output-only, ~60-80 LOC + snapshot tests. ^t-b62a38
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 38c2b58cd1b5716d2f27fd45fe54081be0be0730
  - relayed_by:
    - decided_by: leif
    - words: yes
    - where: pi chat session 01a26abf-ffc9-7183-8cd3-baf23b3f5b45, 2026-12-14 ~21:20 local — Leif's 'yes' replying to my scope-gate ask for the newcomer-output-clarity change (stage-aware Run lines, passthrough stderr Next lines, wrapper-naming ready fix lines, missing-delta finding; output-only ~60-80 LOC). Recorded by the GLM orchestrator seat. Execution plan stated in the same message: qwen4-worker implements red-first, GLM second-family review, gemini stranger-lens check.
    - recorded_by: pi agent (GLM-5.3-Flash orchestrator seat, newcomer-output-clarity)
    - summary_digest: 94a7e50ef1ed40f909898f622cc89a18a8d4de30d10d9fb461823ca066e8886a
    - list: 03117b6431c7
    - native: specsync change approve chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - actor: 0xLeif
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:11:37Z · advance · intent → design ·  ^t-9e0bec
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 38c2b58cd1b5716d2f27fd45fe54081be0be0730
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:11:37Z · advance · design → plan ·  ^t-6b2289
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 38c2b58cd1b5716d2f27fd45fe54081be0be0730
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:11:38Z · advance · plan → build · native:approved ^t-d913da
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - gate: native:approved
  - revision: 38c2b58cd1b5716d2f27fd45fe54081be0be0730
  - by: unknown agent (hc t1t7)
- 2026-12-14T04:11:44Z · advance · build → test · native:approved ^t-7b1283
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - gate: native:approved
  - revision: 4482ea9247a2986b19c68526db3f02dba271820c
  - by: unknown agent (hc t1t7)
- 2026-12-14T05:19:33Z · direct-native-write · test → test · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state approved → draft ^t-20d65f
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 4482ea9247a2986b19c68526db3f02dba271820c
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: approved
    - after_state: draft
  - by: unknown agent (hc t1t7)
- 2026-12-14T05:19:33Z · direct-native-write · test → test · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-c75804
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 4482ea9247a2986b19c68526db3f02dba271820c
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1t7)
- 2026-12-14T05:19:33Z · advance · test → accept · native:approved ^t-aef162
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - gate: native:approved
  - revision: 4482ea9247a2986b19c68526db3f02dba271820c
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:13Z · gate-opened · accept → accept · Scope approval (round 2) for chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix — extended AC4 (raw specsync status/check sites), send-back re-scope ^t-5dd4f2
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - holds: intent
  - drives: approve
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:20Z · direct-native-write · accept → accept · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-95db60
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:20Z · direct-native-write · accept → accept · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state draft → approved ^t-0bb06f
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: draft
    - after_state: approved
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:20Z · direct-native-write · accept → accept · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state verifying → draft ^t-d4482d
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: verifying
    - after_state: draft
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:20Z · direct-native-write · accept → accept · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: approvals.json changed; state stays draft ^t-8e8b32
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - approvals.json: changed
    - before_state: draft
    - after_state: draft
  - by: unknown agent (hc t1t7)
- 2026-12-14T14:39:20Z · gate-closed · accept → accept · Scope approval (round 2) for chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix — extended AC4 (raw specsync status/check sites), send-back re-scope ^t-57e36d
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 3de36894f12237dd846ec76b9435bcb5f9bba2c0
  - relayed_by:
    - decided_by: leif
    - words: yes
    - where: pi chat (this session), message 'Merge 464, yes, and ship 1175' — the 'yes' answered the clarity round-2 scope ask, 2026-12-14
    - recorded_by: GLM-5.3-Flash orchestrator (pi, omlx)
    - summary_digest: 8b15fceb4215b8dc34a361f5f0ee913260b8c0faa3cc5ecee7854e2e19870e56
    - list: 04d6932783f6
    - native: specsync change approve chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - actor: 0xLeif
  - by: unknown agent (hc t1t7)
- 2026-12-14T15:01:16Z · gate-opened · accept → accept · Implementation review of chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix ^t-4cd10a
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: 1b8e528f6180260d14dc6b65c85002b80850dea2
  - holds: accept
  - drives: review
  - by: unknown agent (hc t1t7)
- 2026-12-14T15:05:37Z · direct-native-write · accept → accept · chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix's lifecycle records changed outside Chough: state.json changed, approvals.json changed; state stays approved ^t-c0e636
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: c128b905afeb64a2a686e14afde824759be04d50
  - direct_write:
    - change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - files:
      - state.json: changed
      - approvals.json: changed
    - before_state: approved
    - after_state: approved
  - by: unknown agent (hc t1t7)
- 2026-12-14T15:05:37Z · gate-closed · accept → accept · Implementation review of chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix ^t-3cd6fd
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - revision: c128b905afeb64a2a686e14afde824759be04d50
  - relayed_by:
    - decided_by: leif
    - words: ship clarity and merge 1176
    - where: pi chat (this session), message 'ship clarity and merge 1176', 2026-12-14
    - recorded_by: GLM-5.3-Flash orchestrator (pi, omlx)
    - summary_digest: 7e764f45556a1b21ba04cfdd1858e18f7739125c1a9904f3cf04a959b2a20205
    - list: 59ed8bca4f29
    - native: specsync change review chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
    - actor: 0xLeif
  - by: unknown agent (hc t1t7)
- 2026-12-14T15:05:38Z · advance · accept → done · native:archived ^t-1641fa
  - native_change: chough-s-own-output-teaches-the-lifecycle-stage-aware-run-lines-passthrough-stderr-next-lines-wrapper-naming-ready-fix
  - gate: native:archived
  - revision: c128b905afeb64a2a686e14afde824759be04d50
  - by: unknown agent (hc t1t7)
