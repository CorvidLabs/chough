---
change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
artifact: context
---

# Context

Filed bug `2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history` (also Rank 2 in the recovered 2026-12-14 Grok fork-model review): `chough inbox fold` in `src/sessions.rs` currently throws away `entry.from` when pushing text into `decisions`, `completed`, and `open_questions`, and blindly promotes `observation` entries into `session.observations` even when `evidence::is_present` is false. This breaks multi-agent attribution and lets unrecorded observation IDs enter the checkpoint.
