---
change: inbox-fold-preserves-from-attribution-and-skips-unrecorded-observation-ids
artifact: tasks
---

# Tasks

- [x] Add red-first integration tests in `tests/sessions.rs` pinning `from <name>: <text>` attribution and skipping unrecorded observation IDs on `chough inbox fold`
- [x] Update `InboxCommand::Fold` in `src/sessions.rs` to preserve `from` attribution and skip unrecorded observations with stderr warning and JSON `skipped`
- [x] Update existing `tests/sessions.rs` assertions for recorded observation folding and `from` prefix
- [x] Add case definition `.chough/cases/history.inbox-fold.cases.toml` and changelog fragment `changelog.d/2026-12-16-inbox-fold-attribution.md`
- [x] Run `fledge run fmt`, `fledge run test`, and `fledge run lint`
