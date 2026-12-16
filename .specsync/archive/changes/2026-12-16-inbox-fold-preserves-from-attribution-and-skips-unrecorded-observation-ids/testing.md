---
change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
artifact: testing
---

# Testing

- Integration tests in `tests/sessions.rs`:
  - `inbox_fold_preserves_from_attribution_in_session_and_story`: adds decision, completed, and question entries from `agent-2`, folds them, verifies `from agent-2: <text>` in checkpoint JSON and `session.md`.
  - `inbox_fold_skips_unrecorded_observation_until_recorded`: adds an unrecorded observation and a valid completed entry, folds, verifies the completed entry folds while the unrecorded observation stays unfolded in `agent/inbox/`, is absent from `session.observations`, is named in JSON `skipped`, and warns on stderr; then records the evidence entry and folds again to verify it promotes cleanly.
- Case definition `.chough/cases/history.inbox-fold.cases.toml` bound to `REQ-history-009` and `DRIVE-3`.
- Full `fledge run fmt`, `fledge run test`, `fledge run lint`.
