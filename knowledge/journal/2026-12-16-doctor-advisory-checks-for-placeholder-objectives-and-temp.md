---
id: 2026-12-16-doctor-advisory-checks-for-placeholder-objectives-and-temp
title: Doctor advisory checks for placeholder objectives and temp paths
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-16
time: 2026-12-16T15:50:02Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-16-feat-doctor-advisory-checks.md
  - .specsync/archive/changes/2026-12-16-doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths/
record: .chough/archive/sessions/2026-12-16-feat-doctor-advisory-checks.md
actor:
  - terminal: t1x6
---
# Doctor advisory checks for placeholder objectives and temp paths

Added REQ-cli-079 advisory findings to chough doctor: placeholder_objective (open sessions still holding default objective) and ephemeral_tmp_path (open session evidence files referencing system temp directories). Both are read-only, exit 0, and make no native reads. Verified: tests/doctor.rs 36/36, clippy clean, both new cases passed.

Read more: [the story](../../.chough/archive/sessions/2026-12-16-feat-doctor-advisory-checks.md) · [the archived change](../../.specsync/archive/changes/2026-12-16-doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths/)
