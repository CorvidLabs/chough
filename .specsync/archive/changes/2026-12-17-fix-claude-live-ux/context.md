---
change: fix-claude-live-ux
artifact: context
---

# Context

During live dogfooding of `chough` (Claude session `t25d`), three UX paper cuts surfaced:
1. After PR #502 fell back to the session slug for the journal post filename and title when the objective is the default placeholder (`"Describe the current objective before beginning work."`), `derived_body` in `src/journal.rs` still pulled `record.scalar("objective")` directly, printing the placeholder text in the post body.
2. `chough skill status` reports `"state": "known-outdated"` alongside `"action": "none"` (pinned by existing tests), which reads like nothing needs to be done even when `chough skill update` can refresh the files.
3. `chough stage advance --to done` archives the session into `.chough/archive/sessions/<id>.md` while keeping uncommitted files in `.chough/sessions/<id>/`, without telling the caller to commit the archived story and journal post and then run `chough doctor --fix --session <id>`.
