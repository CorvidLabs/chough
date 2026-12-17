---
change: fix-w3-finish-parity
artifact: requirements
---

# Requirements

- `chough session finish` writes the shipped journal post and deferred librarian hint identically to a move into `done`, documented in `docs/cli.md` and covered in `tests/sessions.rs`.
- `chough doctor --fix` archives a finished session through `session finish`'s full path.
- `chough session --help` lists `finish` in its subcommand enumeration.
- `skills/chough-workflow/references/stages.md` and `.agents/skills/chough-workflow/references/stages.md` stay byte-identical and name `session finish` as the stranded-session exit, with `tests/fixtures/skill-releases/manifest.json` and `tests/skill_releases.rs` updated accordingly.
- Changelog entry added in `changelog.d/2026-12-17-fix-w3-finish-parity.md`.
