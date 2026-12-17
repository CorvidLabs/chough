---
change: fix-ready-polish
artifact: plan
---

# Plan

## Approach

Cherry-pick the three reviewed commits (`36757646`, `5ccf9b07`, `2b038b3d`) in order onto `fix/ready-underscore-and-polish` (base `8fb38fcd`), add `changelog.d/2026-12-17-fix-ready-polish.md`, run formatting, clippy, and targeted tests, and complete the Chough + SpecSync `--no-spec-change` lifecycle to `done`.

## Out of scope

- Canonical spec edits.
- Merging the resulting PR.
- Unrelated refactors outside the declared affected paths.

## Steps

1. Approve the native change scope under `antigravity-agent`.
2. Cherry-pick `36757646`, `5ccf9b07`, and `2b038b3d` cleanly.
3. Add `changelog.d/2026-12-17-fix-ready-polish.md`.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests (`ready`, `evidence`, `docs`, `native`, `skill_releases`).
5. Complete SpecSync verification, review (`--reviewer antigravity-agent --verdict pass`), and `chough change ship fix-ready-polish`.
6. Remove the archived session folder via `chough doctor --fix --session 2026-12-17-fix-ready-polish` and verify `chough doctor` exits 0.

## Risks

- Minor conflict risk on cherry-pick if `8fb38fcd` diverged from the commits' original parents; verify diffs cleanly.

## Constraints consulted

- `AGENTS.md`: session-per-PR, changelog fragment in `changelog.d/`, trailing newlines, never claim a human decision not made by the human.
