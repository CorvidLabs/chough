---
change: fix-485
artifact: context
---

# Context

On CorvidLabs/chough#485, PRs with an open SpecSync change at `accept` showed only a failing `Archive` job and every other CI job (`Product`, `MSRV`, `Fledge / HI / SpecSync`, `Host matrix self-test`, `CI gate fixtures`, `SpecSync Archive`) skipped behind `needs: archive-gate`. Reviewers could not see real test or build results until after implementation review and archive closure.

On issue #485, Leif (0xLeif) selected Option 1: decouple `Product`, `MSRV`, `Host matrix self-test`, `Fledge / HI / SpecSync`, and `CI gate fixtures` from `needs: archive-gate` in `.github/workflows/ci.yml` so PR reviewers see real test results while a PR is at `accept`, while keeping `Archive` as a standalone required merge gate.

`SpecSync Archive` shards (`archive` job) continue to depend on `archive-gate` because every shard fails on any open change under `.specsync/changes/`, so gating those four parallel runners on `archive-gate` avoids wasted CI minutes while a change is open.

Authorization: Leif's Option 1 direction on CorvidLabs/chough#485; self-ship under agent actor `antigravity-agent` on this dogfood repo with no configured human identity.
