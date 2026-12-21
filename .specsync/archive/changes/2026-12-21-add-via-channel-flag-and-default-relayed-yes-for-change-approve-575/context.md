---
change: add-via-channel-flag-and-default-relayed-yes-for-change-approve-575
artifact: context
---

# Context

`chough change approve` hard-coded `relayed=pi chat` in `src/change.rs::relay_note`, mislabeling approvals relayed from Claude Code, Antigravity, Codex, or other tools (#575). This change adds optional `--via <channel>` and defaults to `relayed=yes` when omitted.
