---
change: fix-journal-placeholder-slug
artifact: requirements
---

# Requirements

1. In `src/journal.rs`, when `post_for_story` (used by `post_for_done` and `post_for_close`) derives a journal post title from a session without an explicit `title`, and the session's `objective` is empty or equals the default placeholder `"Describe the current objective before beginning work."`, it must fall back to a human-readable title derived from the session ID's slug (stripping any leading `YYYY-MM-DD-` date prefix and replacing `-` with spaces) so the post filename and title never use `describe-the-current-objective-before-beginning-work`.
2. In `tests/journal.rs`, add a regression test verifying that closing and finishing sessions whose objective is still the default placeholder write journal posts named after the session slug rather than `describe-the-current-objective-before-beginning-work`.
3. In `.gitignore`, ignore `__pycache__/` and `*.pyc`.
4. Add a changelog fragment `changelog.d/2026-12-17-fix-journal-placeholder-slug.md`.
