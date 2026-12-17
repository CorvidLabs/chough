---
change: fix-doctor-hygiene
artifact: plan
---

# Plan

## Approach

Cherry-pick the three GLM-reviewed commits (`90e1900d`, `922af79e`, `45842b61`) onto `fix/doctor-journal-temp-rootcode`, apply the 1-line `!indent` guard in `src/doctor.rs` so nested `files:` keys are ignored, and add the changelog fragment.

## Out of scope

- Canonical spec changes (`--no-spec-change`).
- Remaining parts of `#357` beyond root-code `files:` parsing styles.
- Merging the PR.

## Steps

1. Approve the `--no-spec-change` definition under `antigravity-agent`.
2. Cherry-pick `90e1900d`, `922af79e`, and `45842b61` in order.
3. Apply the `!indent` guard to `files:` detection in `src/doctor.rs` and add/verify unit test coverage if helpful.
4. Add `changelog.d/2026-12-17-fix-doctor-hygiene.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test doctor --test journal --test vault`.
6. Complete SpecSync review (`antigravity-agent`) and `chough change ship fix-doctor-hygiene`, clean archived session with `chough doctor --fix --session 2026-12-17-fix-doctor-hygiene`, and verify `chough doctor` exits 0.

## Risks

- Minor conflict or formatting drift when cherry-picking; mitigated by running `cargo fmt`, `cargo clippy`, and integration tests.

## Constraints consulted

- Never claim human decisions not made by Leif; use `antigravity-agent` for agent-driven approvals/reviews.
- Keep `changelog.d` entries as `- ` bullets with no `#` heading.
