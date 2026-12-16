---
kind: bug
id: 2026-12-14-session-new-in-a-shared-worktree-silently-flips-the-shared
aliases: []
title: session new in a shared worktree silently flips the shared active pointer with no parent link, stranding the prior session's criteria and stage
status: verified
classification: unclassified
scope: in-scope
impact: Not yet assessed.
criteria: []
requirements: []
cases: []
evidence:
  - 2026-12-16-fix-session-new-pointer-warning/2026-12-16-session-new-pointer-flip-red-first-repro
  - 2026-12-16-fix-session-new-pointer-warning/2026-12-16-tc-history-session-new-pointer-warning
receipts: []
environment: "chough 0.6.5, fresh-init scratch repo, gemini-4-neon-medium, 2026-12-14. Note: the shared-pointer behavior itself is documented (REQ-cli-037); the finding is the missing warning/parent-link"
revision: 61d6df190e82135889ce18c9bdbc8b4d2702b0c1
found_by: unknown agent (hc t1t7) (manual report)
session: 2026-12-14-chough-on-chough-affected-paths
actor:
  - terminal: t1t7
related: []
created: 2026-12-14T04:24:56Z
updated: 2026-12-16T15:41:35Z
---
# session new in a shared worktree silently flips the shared active pointer with no parent link, stranding the prior session's criteria and stage

**What happened:** Stranger-lens dogfood run B (gemini-4-neon, 2026-12-14): chough session new dffb-task-step2 silently changed the worktree's active session to the new one, with no --parent/--fork flag, no inheritance of the prior session's criteria (DF-1) or stage, and any concurrent agent not passing --session or CHOUGH_SESSION would silently write to the wrong session

Actual: Silent pointer flip; no parent linkage anywhere

**Steps:** Trigger: two agents share a checkout; one runs chough session new for a sub-task

**Expected:** session new warns when other open sessions exist and offers a parent link (or the docs/next output teaches CHOUGH_SESSION/--session isolation); a child session can reference its parent

**Why it matters:** Not yet assessed.

**Fix:** Updated src/sessions.rs (create_with_previous + SessionCommand::New) to print a stderr warning naming the previous and new session IDs and --session/CHOUGH_SESSION, and include previous in JSON output whenever chough session new flips an active pointer. Verified by TC-history-session-new-pointer-warning.

## Log

- 2026-12-14T04:24:56Z · Reported (manual report) · by unknown agent (hc t1t7)
- 2026-12-16T15:38:59Z · status: open -> verified; evidence: [2026-12-16-session-new-pointer-flip-red-first-repro](../sessions/2026-12-16-fix-session-new-pointer-warning/evidence/2026-12-16-session-new-pointer-flip-red-first-repro.md), [2026-12-16-tc-history-session-new-pointer-warning](../sessions/2026-12-16-fix-session-new-pointer-warning/evidence/2026-12-16-tc-history-session-new-pointer-warning.md); fix: Updated src/sessions.rs (create_with_previous + SessionCommand::New) to print a stderr warning naming the previous and new session IDs and --session/CHOUGH_SESSION, and include previous in JSON output whenever chough session new flips an active pointer. Verified by TC-history-session-new-pointer-warning. · by unknown agent (hc t1x6)
- 2026-12-16T15:41:35Z · Evidence now in its archived session: [2026-12-16-session-new-pointer-flip-red-first-repro](../archive/sessions/2026-12-16-fix-session-new-pointer-warning.md), [2026-12-16-tc-history-session-new-pointer-warning](../archive/sessions/2026-12-16-fix-session-new-pointer-warning.md) · by unknown agent (hc t1x6)
