---
change: release-prep-0-6-6
artifact: docs
---

# Docs

- `CHANGELOG.md`: assemble all 20 fragments from `changelog.d/` under `## [0.6.6] - 2026-12-17` and add the `[0.6.6]` release tag link at the bottom via `python3 tools/changelog.py --release 0.6.6 --date 2026-12-17`.
- `knowledge/index.md` and `knowledge/journal/feed.xml`: rebuilt after archiving the session via `fledge run release-check` (`chough library index` + `chough library index --check`).
