---
id: 2026-12-17-decouple-ci-product-and-check-jobs-from-archive-gate
title: Decouple CI product and check jobs from archive-gate
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T04:36:21Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-485.md
  - .specsync/archive/changes/2026-12-17-fix-485/
record: .chough/archive/sessions/2026-12-17-fix-485.md
actor:
  - terminal: t1x6
---
# Decouple CI product and check jobs from archive-gate

Decoupled Product, MSRV, Fledge / HI / SpecSync, Host matrix self-test, and CI gate fixtures from needs: archive-gate in .github/workflows/ci.yml while keeping Archive standalone and SpecSync Archive shards gated on it (#485). Updated tests/package.rs, docs/ci.md, TC-cli-0110, and changelog.d. Verified YAML syntax, package (38), docs (23), linux_image (5), flake-window (27), fmt, lint, and TC-cli-0110.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-485.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-485/)
