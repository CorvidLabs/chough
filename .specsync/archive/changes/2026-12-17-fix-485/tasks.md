---
change: fix-485
artifact: tasks
---

# Tasks

- [x] Remove `needs: archive-gate` from `product`, `msrv`, `native-gates`, `host-matrix-selftest`, and `ci-fixtures` in `.github/workflows/ci.yml`, keeping `archive-gate` standalone and `needs: archive-gate` on `archive`
- [x] Update `tests/package.rs` to verify decoupled CI jobs do not depend on `archive-gate` and `archive` still does
- [x] Update `docs/ci.md` and `.chough/cases/cli.cases.toml` (`TC-cli-0110`) to match the decoupled CI workflow
- [x] Add `changelog.d/2026-12-17-fix-485.md`
