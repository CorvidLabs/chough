---
kind: session
id: 2026-12-22-non-ascii-git-paths
aliases: [non-ascii-git-paths]
objective: Read file names Git would quote as they are on disk
intent_scope: ""
modules: [cli, records]
stage: done
stage_status: active
iteration: 1
callers: []
native_change: non-ascii-git-paths
pr: ""
criteria: [DRIVE-18]
requirements: []
cases: []
design: []
files: []
observations: []
bugs: []
blockers: []
waiting_on_human: []
run_consents: []
next: Continue done
---
# Read file names Git would quote as they are on disk

## Goal

Read file names Git would quote as they are on disk

## Where it stands

## Decisions and why

- 0xLeif decided "Approve the scope of non-ascii-git-paths": "fix the small follow-ups in aviary, chough and jackdaw" (Claude Code chat, 2026-12-22; asking for a list of follow-ups that included "Chough: check whether files with non-English names are misread in subfolder projects."); recorded by claude-code-t2ht; a relayed claim, not authenticated; native approval driven by the gate close as 0xLeif (relayed: human words quoted above, recorded by claude-code-t2ht; a relayed claim, not authenticated)
- 0xLeif decided "Implementation review of non-ascii-git-paths": "yes" (Claude Code chat, 2026-12-22; answering "Do you approve the implementation of the Chough file-name fix and the Jackdaw Blender script fix, and may I push all three follow-up branches and open a PR for each once their checks pass, then prepare the Chough release as 0.9.1?"); recorded by claude-code-t2ht; a relayed claim, not authenticated; ran specsync change review non-ascii-git-paths as 0xLeif with verdict pass

## What was verified

## Open threads

## Timeline

- 2026-12-22T21:28:36Z · start · intent → intent · Read file names Git would quote as they are on disk ^t-69cfb8
  - revision: b67577051a54decb454618674819768c9aa6d931
  - by: claude-code (hc t2ht)
- 2026-12-22T21:28:36Z · advance · intent → design ·  ^t-ff3800
  - revision: b67577051a54decb454618674819768c9aa6d931
  - by: claude-code (hc t2ht)
- 2026-12-22T21:29:51Z · skip · design → plan · Nothing visual or interactive is designed here ^t-5ba922
  - native_change: non-ascii-git-paths
  - revision: b67577051a54decb454618674819768c9aa6d931
  - by: claude-code (hc t2ht)
- 2026-12-22T21:29:51Z · gate-opened · plan → plan · Approve the scope of non-ascii-git-paths ^t-b58371
  - native_change: non-ascii-git-paths
  - revision: b67577051a54decb454618674819768c9aa6d931
  - holds: plan
  - drives: approve
  - by: claude-code (hc t2ht)
- 2026-12-22T21:29:51Z · gate-closed · plan → plan · Approve the scope of non-ascii-git-paths ^t-0e9ada
  - native_change: non-ascii-git-paths
  - revision: b67577051a54decb454618674819768c9aa6d931
  - relayed_by:
    - decided_by: 0xLeif
    - words: fix the small follow-ups in aviary, chough and jackdaw
    - where: Claude Code chat, 2026-12-22; asking for a list of follow-ups that included "Chough: check whether files with non-English names are misread in subfolder projects."
    - recorded_by: claude-code-t2ht
    - native: specsync change approve non-ascii-git-paths
    - actor: 0xLeif
  - by: claude-code (hc t2ht)
- 2026-12-22T21:29:58Z · advance · plan → build · native:approved ^t-0afa60
  - native_change: non-ascii-git-paths
  - gate: native:approved
  - revision: b67577051a54decb454618674819768c9aa6d931
  - by: claude-code (hc t2ht)
- 2026-12-22T21:30:00Z · advance · build → test · native:approved ^t-ac4418
  - native_change: non-ascii-git-paths
  - gate: native:approved
  - revision: 9ce69b168ff8086e3db72497b9eee9b9b9879638
  - by: claude-code (hc t2ht)
- 2026-12-22T21:31:28Z · advance · test → accept · native:verifying ^t-cd670c
  - native_change: non-ascii-git-paths
  - gate: native:verifying
  - revision: bc0524ea42ff5ad6c2a0e72a1c95989843bb3fde
  - by: claude-code (hc t2ht)
- 2026-12-22T21:31:29Z · gate-opened · accept → accept · Implementation review of non-ascii-git-paths ^t-cb028e
  - native_change: non-ascii-git-paths
  - revision: bc0524ea42ff5ad6c2a0e72a1c95989843bb3fde
  - holds: accept
  - drives: review
  - by: claude-code (hc t2ht)
- 2026-12-22T21:42:13Z · gate-closed · accept → accept · Implementation review of non-ascii-git-paths ^t-94b3c9
  - native_change: non-ascii-git-paths
  - revision: 9adf069745521cdef95ead4396b21cf6ab33bf08
  - relayed_by:
    - decided_by: 0xLeif
    - words: yes
    - where: Claude Code chat, 2026-12-22; answering "Do you approve the implementation of the Chough file-name fix and the Jackdaw Blender script fix, and may I push all three follow-up branches and open a PR for each once their checks pass, then prepare the Chough release as 0.9.1?"
    - recorded_by: claude-code-t2ht
    - native: specsync change review non-ascii-git-paths
    - actor: 0xLeif
  - by: claude-code (hc t2ht)
- 2026-12-22T21:42:15Z · advance · accept → done · native:archived ^t-47d9ae
  - native_change: non-ascii-git-paths
  - gate: native:archived
  - revision: 9adf069745521cdef95ead4396b21cf6ab33bf08
  - by: claude-code (hc t2ht)
