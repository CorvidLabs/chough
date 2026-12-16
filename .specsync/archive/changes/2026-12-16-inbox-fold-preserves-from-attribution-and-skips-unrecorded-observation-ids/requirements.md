---
change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
artifact: requirements
---

# Requirements

Modifies `REQ-history-009` in `specs/history/requirements.md` (via `deltas/history.md`) so `chough inbox fold` preserves `from <name>: <text>` attribution for `decision`, `completed`, and `question` entries, and skips unrecorded `observation` entries instead of promoting them into `session.observations`.
