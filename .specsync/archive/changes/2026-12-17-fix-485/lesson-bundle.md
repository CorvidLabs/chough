# Lesson bundle: fix-485

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 485
- **Kind**: BugFix
- **Paths**: .github/workflows/ci.yml, tests/package.rs, docs/ci.md, .chough/cases/cli.cases.toml, changelog.d/2026-12-17-fix-485.md
- **Acceptance**: Product, MSRV, Fledge / HI / SpecSync, Host matrix self-test, and CI gate fixtures in .github/workflows/ci.yml do not depend on archive-gate; Archive remains a standalone required merge gate and SpecSync Archive shards still need archive-gate; ci.yml parses cleanly as YAML; tests/package.rs verifies the decoupled CI jobs; docs/ci.md reflects the decoupled workflow

## Evidence

- Verification commit: `18e3d6bbe37fe2a9867b269ae9fdfcfa94a9ee5a`
- Base commit: `651a6792c21af334440d339e3080608fcd542cbd`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

On CorvidLabs/chough#485, PRs with an open SpecSync change at `accept` showed only a failing `Archive` job and every other CI job (`Product`, `MSRV`, `Fledge / HI / SpecSync`, `Host matrix self-test`, `CI gate fixtures`, `SpecSync Archive`) skipped behind `needs: archive-gate`. Reviewers could not see real test or build results until after implementation review and archive closure.

On issue #485, Leif (0xLeif) selected Option 1: decouple `Product`, `MSRV`, `Host matrix self-test`, `Fledge / HI / SpecSync`, and `CI gate fixtures` from `needs: archive-gate` in `.github/workflows/ci.yml` so PR reviewers see real test results while a PR is at `accept`, while keeping `Archive` as a standalone required merge gate.

`SpecSync Archive` shards (`archive` job) continue to depend on `archive-gate` because every shard fails on any open change under `.specsync/changes/`, so gating those four parallel runners on `archive-gate` avoids wasted CI minutes while a change is open.

Authorization: Leif's Option 1 direction on CorvidLabs/chough#485; self-ship under agent actor `antigravity-agent` on this dogfood repo with no configured human identity.

## From the change's design.md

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

## From the change's testing.md

# Testing

- Parse `.github/workflows/ci.yml` with Python/Ruby YAML parser to verify valid YAML syntax and job `needs` graph.
- Run `cargo test --locked --test package -- versions_agree_across_readme_agents_ci_and_specsync_config` and the full `package` test target.
- Run `python3 .github/scripts/test-specsync-archive.py` and `python3 .github/scripts/test-flake-window.py`.
- Run `fledge run fmt`, `fledge run lint`, and `chough doctor`.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
