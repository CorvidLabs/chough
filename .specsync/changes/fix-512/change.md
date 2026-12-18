---
id: fix-512
state: verifying
type: feature
base_commit: d7d2e5d6ff2c0d478f37af44da8b793696ef3e52
---

# Fix 512

## Intent

fix 512

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- skills/chough-workflow/references/checkpoint.md and .agents/skills/chough-workflow/references/checkpoint.md document explicit --holds (and refused:gate-holds-unstated), --move-gate, and Stage lag:; KNOWN_PREVIOUS records the v0.6.7 checkpoint.md digest; manifest.json and MANIFEST_SHA256 are updated; cargo fmt --check, clippy, and skill_releases/cli/checkpoint tests pass

## No-spec Rationale

REQ-cli-016 and REQ-cli-081 already specify skill bundle digest tracking and stage lag / --move-gate / --holds behavior; this change updates only the workflow skill reference and its digest pins.
