---
change: fix-512
artifact: tasks
---

# Tasks

- [x] Update `skills/chough-workflow/references/checkpoint.md` and `.agents/skills/chough-workflow/references/checkpoint.md`
- [x] Add previous `references/checkpoint.md` digest to `KNOWN_PREVIOUS` in `src/skill.rs`
- [x] Update `tests/fixtures/skill-releases/manifest.json` and `MANIFEST_SHA256` in `tests/skill_releases.rs`
- [x] Add `changelog.d/2026-12-18-fix-512.md`
- [x] Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and `cargo test --locked --test skill_releases --test cli --test checkpoint`

Post-verification: archive change, finish session, push branch `fix/512-skill-move-gate`, and open PR referencing `Fixes #512`.
