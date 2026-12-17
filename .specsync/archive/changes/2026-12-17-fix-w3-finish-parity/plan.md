---
change: fix-w3-finish-parity
artifact: plan
---

# Plan

## Approach

Cherry-pick the four Wave 3 `#460` parity commits (`94b77451`, `a3ce8d81`, `53f07108`, `bbf8d7cd`) in order onto `fix/wave3-session-finish-parity` (base `f720b68f`), add the changelog fragment, verify formatting, clippy, and targeted tests, and complete the Chough + SpecSync `--no-spec-change` lifecycle.

## Out of scope

- Any canonical spec edits (`--no-spec-change`).
- Merging the PR.

## Steps

1. Cherry-pick `94b77451`, `a3ce8d81`, `53f07108`, and `bbf8d7cd` in order.
2. Verify `skills/chough-workflow/references/stages.md` and `.agents/skills/chough-workflow/references/stages.md` are byte-identical.
3. Add `changelog.d/2026-12-17-fix-w3-finish-parity.md`.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests (`sessions`, `doctor`, `skill_releases`, `docs`).
5. Complete SpecSync approval, check, review, and `chough change ship`, then run `chough doctor --fix` and verify `chough doctor` exits 0.

## Risks

- Skill release hash mismatch if `stages.md` or its `.agents/` mirror drifts; verified by `tests/skill_releases.rs` and `diff`.

## Constraints consulted

- No canonical spec changes (`--no-spec-change`).
- Keep `skills/` and `.agents/skills/` mirrors byte-identical.
