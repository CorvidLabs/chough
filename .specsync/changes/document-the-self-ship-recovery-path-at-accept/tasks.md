---
change: document-the-self-ship-recovery-path-at-accept
artifact: tasks
---

# Tasks

- Add the recovery subsection to both accept.md copies.
- Mark the 0.6.5 accept.md digest known-outdated in `src/skill.rs`.
- Re-pin `tests/fixtures/skill-releases/manifest.json` and `MANIFEST_SHA256`.
- Changelog fragment; `cargo test --locked --test skill_releases --test docs`, clippy, fmt.
