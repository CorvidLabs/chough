---
change: fix-doctor-hygiene
artifact: tasks
---

# Tasks

- [x] Open Chough session `fix-doctor-hygiene` and native `--no-spec-change` change `fix-doctor-hygiene`.
- [x] Cherry-pick `90e1900d` (#427), `922af79e` (#385), and `45842b61` (#357 part 1).
- [x] Apply `!indent` guard on top-level `files:` detection in `src/doctor.rs`.
- [x] Add `changelog.d/2026-12-17-fix-doctor-hygiene.md`.
- [x] Run `cargo fmt`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted tests (`doctor`, `journal`, `vault`).

Post-verification steps (plain text):
- Run `specsync change review fix-doctor-hygiene --reviewer antigravity-agent --verdict pass` and `chough change ship fix-doctor-hygiene`.
- Remove archived session folder via `chough doctor --fix --session 2026-12-17-fix-doctor-hygiene` and verify `chough doctor` exits 0.
- Push `fix/doctor-journal-temp-rootcode` and open PR referencing `Fixes #427`, `Fixes #385`, `Refs #357`.
