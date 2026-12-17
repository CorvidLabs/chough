---
change: fix-claude-live-ux
artifact: requirements
---

# Requirements

No canonical spec requirements change (`--no-spec-change`). Observable outcomes:
- When a session's objective is empty or `PLACEHOLDER_OBJECTIVE`, the generated journal post title and derived body both use the derived session-slug title and never contain `"Describe the current objective before beginning work."`.
- When `chough skill status` finds any `known-outdated` or `missing` file, it emits a top-level `"hint"` telling the caller to run `chough skill update` while keeping per-file `"action": "none"` intact; when all files are current, `"hint"` is omitted.
- When `chough stage advance` into `done` archives a session and leaves kept files in `.chough/sessions/<id>/`, the JSON report includes `applied.finish_archive` and the default text summary includes a `Finish archive:` line instructing the caller to commit the archived story and journal post, then run `chough doctor --fix --session <id>`.
