---
kind: bug
id: 2026-12-14-daemon-spawn-failed-fixed-seat-spawn-names-collide-with-still
aliases: []
title: "daemon spawn-failed: fixed seat spawn names collide with still-live prior sessions (name_taken), killing every later slot for that seat"
status: open
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence: []
receipts: []
environment: tob main @ 8eaa872c, macOS, daemon launchd plist dev.0xleif.tob.daemon; repro from daemon-state.json + herdr ls, 2026-12-14
revision: 4376f18681d8d12994af5813bdb89f3f34878647
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-12-autoresearch-cli-latency
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T01:27:33Z
updated: 2026-12-14T01:27:33Z
---
# daemon spawn-failed: fixed seat spawn names collide with still-live prior sessions (name_taken), killing every later slot for that seat

**What happened:** tob daemon jobs for seats bonsai and weekly-facts fail outcome=error reason=spawn-failed with stderr detail 'harness: hc exited 1' (no JSON kind) since 2026-12-10/12, while night-readme-recheck (whose session ends) keeps succeeding; herdr ls shows stale live sessions tob-bonsai and tob-weekly-facts from earlier runs holding the exact spawn names the daemon reuses (AgentCommandHarness.spawnName = tob-<seat.name>), so hc refuses the spawn and no JSON kind is emitted to parse

Actual: Every later slot for that seat errors spawn-failed until a human kills the stale terminal

**Steps:** Trigger: leave any daemon seat's spawned session live (worker never exits); next scheduled slot for the same seat tries hc run --bg --name tob-<seat> and exits 1

**Expected:** The daemon either reuses its seat's existing live session, kills-and-respawns it, or names per-slot so a stuck prior session cannot starve the schedule; the hc error kind (name_taken) should surface in the sanitized detail

**Why it matters:** Not yet assessed.

**Fix:** Not fixed yet.

## Log

- 2026-12-14T01:27:33Z · Reported (manual report) · by unknown agent (hc t1t7)
