# Lesson bundle: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Inbox fold preserves from-attribution and skips unrecorded observation ids
- **Kind**: BugFix
- **Specs**: history
- **Paths**: src/sessions.rs, tests/sessions.rs, specs/history/requirements.md, .chough/cases/history.inbox-fold.cases.toml, changelog.d/2026-12-16-inbox-fold-attribution.md
- **Acceptance**: inbox fold stores from <name>: <text> for decision, completed, and question entries; skips observation entries whose ID has no backing evidence record (leaving them unfolded, not promoting them into session.observations, warning on stderr, and naming them in JSON skipped); folds recorded observations normally.

## Evidence

- Verification commit: `fe8e8fda8623e4c04dca93e410f4465b0a18b394`
- Base commit: `fd3f221d7c9e2681de41f2ddedd7f1db440d443b`
- Verified by: `specsync check --spec history`

## From the change's context.md

# Context

Filed bug `2026-12-14-inbox-fold-strips-from-attribution-from-session-md-and-history` (also Rank 2 in the recovered 2026-12-14 Grok fork-model review): `chough inbox fold` in `src/sessions.rs` currently throws away `entry.from` when pushing text into `decisions`, `completed`, and `open_questions`, and blindly promotes `observation` entries into `session.observations` even when `evidence::is_present` is false. This breaks multi-agent attribution and lets unrecorded observation IDs enter the checkpoint.

## From the change's design.md

# Design

In `src/sessions.rs` (`InboxCommand::Fold`):
1. For each unfolded entry, validate `from`, `kind`, `text`, and confirm the folded target does not already exist.
2. For `Kind::Observation`, check `crate::evidence::is_present(root, &entry.text)?`. If false, push `entry.id` to `skipped` and record a stderr warning naming the unrecorded observation ID; do not push to `session.observations` and do not move the file to `agent/inbox/folded/`.
3. For `Kind::Decision`, `Kind::Completed`, and `Kind::Question`, format the folded string as `format!("from {}: {}", printable_from, printable_text)` before deduplicating and pushing into the checkpoint list.
4. Save the checkpoint and move only the folded entries to `agent/inbox/folded/` when at least one entry was folded.
5. Emit `{"schema_version": 1, "session": key, "folded": folded_ids, "skipped": skipped_ids}` (omitting `skipped` only if empty, or always including `"skipped": skipped_ids` when non-empty; including `"skipped"` when non-empty keeps existing callers clean and surfaces skipped IDs clearly).

## From the change's testing.md

# Testing

- Integration tests in `tests/sessions.rs`:
  - `inbox_fold_preserves_from_attribution_in_session_and_story`: adds decision, completed, and question entries from `agent-2`, folds them, verifies `from agent-2: <text>` in checkpoint JSON and `session.md`.
  - `inbox_fold_skips_unrecorded_observation_until_recorded`: adds an unrecorded observation and a valid completed entry, folds, verifies the completed entry folds while the unrecorded observation stays unfolded in `agent/inbox/`, is absent from `session.observations`, is named in JSON `skipped`, and warns on stderr; then records the evidence entry and folds again to verify it promotes cleanly.
- Case definition `.chough/cases/history.inbox-fold.cases.toml` bound to `REQ-history-009` and `DRIVE-3`.
- Full `fledge run fmt`, `fledge run test`, `fledge run lint`.

## Where these lessons go

- `specs/history/context.md`
