---
id: 2026-12-17-live-dogfood-ux-polish-for-journal-skill-status-and-done
title: Live dogfood UX polish for journal, skill status, and done archive
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T22:43:29Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-claude-live-ux.md
  - .specsync/archive/changes/2026-12-17-fix-claude-live-ux/
record: .chough/archive/sessions/2026-12-17-fix-claude-live-ux.md
actor:
  - terminal: t1x6
---
# Live dogfood UX polish for journal, skill status, and done archive

Fixed placeholder objective leaking into derived journal post bodies, added an actionable chough skill update hint to chough skill status when files are known-outdated or missing while preserving action=none, and added a finish_archive follow-up hint to stage advance into done. Verified with cargo fmt --check, cargo clippy -D warnings, 138 bin unit tests, and 223 targeted integration tests across cli, doctor, journal, skill_releases, and stages.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-claude-live-ux.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-claude-live-ux/)
