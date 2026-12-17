---
change: fix-migrate-421
artifact: plan
---

# Plan

## Approach

Cherry-pick commit `d0c1dc90` into `fix/migrate-symlink-skills`, updating `src/skill.rs` (`update_advice`) and adding the Unix regression test in `tests/migrate.rs`. Add a changelog fragment in `changelog.d/2026-12-17-fix-migrate-421.md`.

## Out of scope

- Changing canonical specs or `chough skill update` behavior itself.
- Modifying unrelated migration follow-ups or symlink handling outside `skill::update_advice`.

## Steps

1. Cherry-pick `d0c1dc90` onto `fix/migrate-symlink-skills`.
2. Add `changelog.d/2026-12-17-fix-migrate-421.md`.
3. Run formatting, clippy, and targeted integration tests (`migrate` and `skill_releases`).
4. Complete the SpecSync + Chough review, ship, and doctor hygiene checks.

## Risks

- Low risk: `update_advice` now matches the existing `uninspected` and actionable-state semantics already used by `skill status` and `known_outdated`.

## Constraints consulted

- `specs/cli/cli.spec.md` (owns `src/skill.rs`).
- Standard `changelog.d/` bullet format (no `#` heading).
