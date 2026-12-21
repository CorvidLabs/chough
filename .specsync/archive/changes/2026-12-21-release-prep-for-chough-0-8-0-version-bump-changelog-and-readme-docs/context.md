---
change: release-prep-for-chough-0-8-0-version-bump-changelog-and-readme-docs
artifact: context
---

# Context

## Problem

Chough 0.8.0 adds cryptographic delegated human approvals and tamper-checked commit attestations (`chough attest`, PR #558) and pins SpecSync to `6.4.4` with single-shard `SpecSync Archive (1/1)` (PR #559). The crate version, `CHANGELOG.md`, `README.md` (`chough attest` section + `attest.svg`), `docs/architecture.md`, `docs/verification.md`, `docs/ci.md`, and `knowledge/` index need to be prepared before tagging `v0.8.0`.

## Goal

Prepare a clean, verified `release-prep: chough 0.8.0` PR ready to merge and tag `v0.8.0`.

## Non-goals

- Changing CLI behavior or requirement contracts (`--no-spec-change`).
