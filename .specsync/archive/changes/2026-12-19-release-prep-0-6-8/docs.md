---
change: release-prep-0-6-8
artifact: docs
---

# Docs

- `CHANGELOG.md`: assemble all 7 fragments from `changelog.d/` under
  `## [0.6.8] - 2026-12-19` with `fledge run changelog -- --release 0.6.8
  --date 2026-12-19`, add the Docs bullet for the `docs/first-run-walkthrough`
  PR to the same section, and add the `[0.6.8]` release tag link at the bottom.
- `knowledge/index.md` and `knowledge/journal/feed.xml`: rebuilt via
  `fledge run release-check` (`chough library index` +
  `chough library index --check`) after the session archives.