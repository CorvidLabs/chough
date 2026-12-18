---
change: release-prep-0-6-7
artifact: context
---

# Context

Main at `1d0f3179` holds 12 merged changes with fragments in `changelog.d/` since `v0.6.6`.
This change prepares the `0.6.7` release-prep pull request per `docs/releasing.md` (version bump in `Cargo.toml` and `Cargo.lock`, assembling all 12 `changelog.d/` fragments into `CHANGELOG.md` dated `2026-12-18`, verifying fmt/clippy/tests/package/publish dry-run, and rebuilding `knowledge/index.md` and `knowledge/journal/feed.xml` after archival).

Out of scope: merging the PR, tagging `v0.6.7`, running `cargo publish`, creating the GitHub release, clean-install observation, and updating the roadmap delivered table (those remain human decisions after merge).
