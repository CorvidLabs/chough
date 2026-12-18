---
id: fix-claude-live-ux
state: archived
type: feature
base_commit: ef45704596fdffb76953f58c9dcdf84c5e634171
---

# Fix-claude-live-ux

## Intent

fix-claude-live-ux

## Affected Canonical Specs

- `records`
- `cli`

## Acceptance Criteria

- 1) Journal posts generated from sessions with empty or placeholder objectives use the derived slug title in both title and body and never print the placeholder text. 2) chough skill status emits a top-level hint naming chough skill update whenever any file is known-outdated or missing while preserving action=none. 3) chough stage advance into done includes an explicit finish_archive hint naming chough doctor --fix --session <id> in both JSON and text summary when archived session files remain kept.

## No-spec Rationale

UX paper-cut fixes in journal placeholder rendering, skill status hint, and done-stage archive follow-up message without changing canonical spec contracts
