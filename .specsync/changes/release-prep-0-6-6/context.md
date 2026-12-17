---
change: release-prep-0-6-6
artifact: context
---

# Context

Main at `d4300479` holds 20 merged changes with fragments in `changelog.d/` since `v0.6.5`.
This change prepares the `0.6.6` release-prep pull request per `docs/releasing.md` (version bump in `Cargo.toml` and `Cargo.lock`, assembling all 20 `changelog.d/` fragments into `CHANGELOG.md` dated `2026-12-17`, verifying package/publish dry-run/tests/fmt/clippy, and rebuilding `knowledge/index.md` and `knowledge/journal/feed.xml` after archival).

Out of scope: merging the PR, tagging `v0.6.6`, running `cargo publish`, creating the GitHub release, clean-install observation, and updating the roadmap delivered table (those remain human decisions after merge).
