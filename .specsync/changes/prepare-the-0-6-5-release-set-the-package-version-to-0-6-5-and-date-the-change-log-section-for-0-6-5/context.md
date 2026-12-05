---
change: prepare-the-0-6-5-release-set-the-package-version-to-0-6-5-and-date-the-change-log-section-for-0-6-5
artifact: context
---

# Context

Three changes are unreleased on main since 0.6.4 (2026-11-27): the delta
requirement-ID parser fix (#456, REQ-cli-073 — SpecSync's canonical
title-case operation headings were refused, found live in tob), the
leak-guard fix for absolute paths (#454), and archive housekeeping (#455).
CI is green at merge commit d15e56f7 (CI 9m40s, labels, CodeQL,
2026-12-05). Per LIFE-25 a weekly 0.x release ships from main when CI is
green; the agent prepares, Leif publishes. Leif asked for the 0.6.5 prep on
2026-12-05 in chat.