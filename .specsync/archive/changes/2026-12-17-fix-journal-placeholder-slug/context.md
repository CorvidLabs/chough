---
change: fix-journal-placeholder-slug
artifact: context
---

# Context

During dogfooding (`t251` and PR `#496`), closing or finishing a session whose objective had not been updated from the default placeholder (`"Describe the current objective before beginning work."`) caused `chough` to generate journal posts named `knowledge/journal/<date>-describe-the-current-objective-before-beginning-work.md` with that placeholder as the title.

Additionally, running Python helper scripts in the repository left untracked `__pycache__/` and `*.pyc` artifacts (e.g., `tools/__pycache__/changelog.cpython-315.pyc`, flagged in `t25b`) because `.gitignore` did not ignore Python bytecode caches.
