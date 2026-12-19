---
change: release-prep-0-6-8
artifact: context
---

# Context

Main at `9f166141` holds 7 merged changes with fragments in `changelog.d/` since
`v0.6.7`: #513 unstick gates held at a lagging stage, #514 test-harness XDG
isolation, #515 rewrite specsync commands in change ready plus pre-approval
companion advisories, #516 gates cleared by `--clear-awaiting-human` marked
withdrawn, #518 workflow skill `--move-gate`/`--holds`/Stage-lag docs, #517
branch-aware session pickup in `chough next`, and #519 `chough ci check`
process gate. This change prepares the `0.6.8` release-prep pull request per
`docs/releasing.md`: version bump in `Cargo.toml` and `Cargo.lock`, assembling
all 7 `changelog.d/` fragments plus a Docs bullet for the pending
`docs/first-run-walkthrough` PR (first-run walkthrough, delta cheatsheet,
troubleshooting) into `CHANGELOG.md` dated `2026-12-19`, verifying
fmt/clippy/tests/package/publish dry-run, and rebuilding `knowledge/index.md`
and `knowledge/journal/feed.xml`.

The dispatch (hc t1x6, 2026-12-18) carries Leif's approval for this release and
the standing authority to push the branch, open the release PR, wait for CI and
for the docs PR to merge to main, then squash-merge, tag `v0.6.8` on
origin/main, push the tag, and create the GitHub release if past releases carry
one. Out of scope for this change: `cargo publish` and the roadmap
delivered-table row, which remain separate steps per `docs/releasing.md`.