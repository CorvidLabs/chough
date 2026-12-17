---
change: fix-485
artifact: design
---

# Design

1. `.github/workflows/ci.yml`:
   - Remove `needs: archive-gate` from `product`, `msrv`, `native-gates`, `host-matrix-selftest`, and `ci-fixtures`.
   - Keep `archive-gate` (`name: Archive`) as a standalone required merge gate.
   - Keep `needs: archive-gate` on `archive` (`SpecSync Archive (${{ matrix.shard }}/4)`), since all four shards fail on any open change under `.specsync/changes/`.
   - Update the comment above `archive-gate` to reflect that only `SpecSync Archive` waits on it.
2. `tests/package.rs`:
   - Update `pin_problems` and `versions_agree_across_readme_agents_ci_and_specsync_config`: replace the check requiring `msrv` to have `needs: archive-gate` with checks that `product`, `msrv`, `native-gates`, `host-matrix-selftest`, and `ci-fixtures` do not declare `needs: archive-gate`, while `archive` keeps `needs: archive-gate`.
3. `docs/ci.md`:
   - Update the workflow overview to document that `Archive` runs as a standalone merge gate, `SpecSync Archive` waits on `Archive`, and `Product`, `MSRV`, `Fledge / HI / SpecSync`, `Host matrix self-test`, and `CI gate fixtures` run independently so reviewers see real results on open PRs.
4. `.chough/cases/cli.cases.toml`:
   - Update `TC-cli-0110` expected description to match the updated `tests/package.rs` check.
5. `changelog.d/2026-12-17-fix-485.md`:
   - Add a changelog fragment summarizing the CI decoupling.
