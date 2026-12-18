---
change: fix-512
artifact: context
---

# Context

PR #513 (#506) added `chough checkpoint --move-gate`, refused `--drives` without `--holds` away from its stage (`refused:gate-holds-unstated`), and added the `Stage lag:` warning in `chough next` (and `docs/cli.md`), while deferring the workflow skill reference update to #512 because updating `skills/chough-workflow/references/checkpoint.md` also requires recording its released digest in `src/skill.rs` (`KNOWN_PREVIOUS`) and updating `tests/fixtures/skill-releases/manifest.json` and `MANIFEST_SHA256` in `tests/skill_releases.rs`.
