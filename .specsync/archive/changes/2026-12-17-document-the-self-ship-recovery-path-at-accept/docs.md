---
change: document-the-self-ship-recovery-path-at-accept
artifact: docs
---

# Docs

- `skills/chough-workflow/references/accept.md` and its `.agents` copy: a short
  "Self-ship with no configured human" recovery after the standing-authority paragraph.
- `src/skill.rs`: the 0.6.5 accept.md digest becomes known-outdated; `tests/fixtures/skill-releases/manifest.json` and its pin in `tests/skill_releases.rs` take the new current digest.
- Changelog fragment `changelog.d/2026-12-17-accept-self-ship-recovery.md`.
