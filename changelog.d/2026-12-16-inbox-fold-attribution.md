- `chough inbox fold` preserves `from <name>: <text>` attribution when folding
  `decision`, `completed`, and `question` inbox entries into `session.md`, and
  skips `observation` entries whose ID has no backing evidence record (leaving
  them unfolded in `agent/inbox/`, warning on standard error, and naming them
  under `skipped` in the JSON output) instead of promoting unrecorded IDs into
  `session.observations` (REQ-history-009, DRIVE-3).
