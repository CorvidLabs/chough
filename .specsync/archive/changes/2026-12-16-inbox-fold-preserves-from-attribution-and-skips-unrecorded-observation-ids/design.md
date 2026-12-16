---
change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
artifact: design
---

# Design

In `src/sessions.rs` (`InboxCommand::Fold`):
1. For each unfolded entry, validate `from`, `kind`, `text`, and confirm the folded target does not already exist.
2. For `Kind::Observation`, check `crate::evidence::is_present(root, &entry.text)?`. If false, push `entry.id` to `skipped` and record a stderr warning naming the unrecorded observation ID; do not push to `session.observations` and do not move the file to `agent/inbox/folded/`.
3. For `Kind::Decision`, `Kind::Completed`, and `Kind::Question`, format the folded string as `format!("from {}: {}", printable_from, printable_text)` before deduplicating and pushing into the checkpoint list.
4. Save the checkpoint and move only the folded entries to `agent/inbox/folded/` when at least one entry was folded.
5. Emit `{"schema_version": 1, "session": key, "folded": folded_ids, "skipped": skipped_ids}` (omitting `skipped` only if empty, or always including `"skipped": skipped_ids` when non-empty; including `"skipped"` when non-empty keeps existing callers clean and surfaces skipped IDs clearly).
