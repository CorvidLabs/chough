---
id: 2026-12-19-prepare-chough-0-6-8-release
title: Prepare Chough 0.6.8 release
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-19
time: 2026-12-19T01:13:46Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-19-release-prep-0-6-8.md
  - .specsync/archive/changes/2026-12-19-release-prep-0-6-8/
record: .chough/archive/sessions/2026-12-19-release-prep-0-6-8.md
actor:
  - terminal: t260
---
# Prepare Chough 0.6.8 release

Prepare Chough 0.6.8 release: bump Cargo.toml/Cargo.lock to 0.6.8, assemble the 7 merged changelog.d fragments plus the docs-PR bullet into CHANGELOG.md, rebuild the knowledge index, verify, and ship the release per the dispatch's Leif approval

Why: pi-t260 (agent, not a human decision): the definition gate for release-prep-0-6-8 is recorded under standing authority because the dispatch relays Leif's approval of this release and covers its scope; chough change approve names only configured humans and recording it in a human's name from a dispatch would fabricate a decision, so the plan.md standing-authority native approval runs as pi-t260 quoting the dispatch, and chough labels it a direct-native-write entry.

Verified: 0.6.8 release prep verified: cargo build exit 0; fledge run fmt (cargo fmt --check) exit 0; fledge run lint (cargo clippy --all-targets -- -D warnings) exit 0; cargo test --locked exit 0, 59 suites, 1152 passed, 0 failed, including…

Read more: [the story](../../.chough/archive/sessions/2026-12-19-release-prep-0-6-8.md) · [the archived change](../../.specsync/archive/changes/2026-12-19-release-prep-0-6-8/)
