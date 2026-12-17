---
id: 2026-12-17-ephemeral-tmp-path-ignores-relative-tmp-folders
title: ephemeral_tmp_path ignores relative tmp folders
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T01:24:30Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-doctor-tmp-path-relative.md
  - .specsync/archive/changes/2026-12-17-ephemeral-tmp-path-ignores-project-relative-tmp-folders/
record: .chough/archive/sessions/2026-12-17-doctor-tmp-path-relative.md
actor:
  - agent: claude-code
    terminal: trlcg
---
# ephemeral_tmp_path ignores relative tmp folders

The ephemeral_tmp_path doctor advisory counts a system temp root only where it starts a path, so project-relative tmp folders under the project or target are no longer reported (REQ-cli-079). Verified: red-first test, doctor 37/37, case TC-cli-doctor-tmp-path-relative passed.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-doctor-tmp-path-relative.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-ephemeral-tmp-path-ignores-project-relative-tmp-folders/)
