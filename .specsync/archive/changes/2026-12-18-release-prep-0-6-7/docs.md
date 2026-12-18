---
change: release-prep-0-6-7
artifact: docs
---

# Docs

- `CHANGELOG.md`: assemble all 12 fragments from `changelog.d/` under `## [0.6.7] - 2026-12-18` and add the `[0.6.7]` release tag link at the bottom via `python3 tools/changelog.py --release 0.6.7 --date 2026-12-18`.
- `knowledge/index.md` and `knowledge/journal/feed.xml`: rebuilt after archiving the session via `fledge run release-check` (`chough library index` + `chough library index --check`).
