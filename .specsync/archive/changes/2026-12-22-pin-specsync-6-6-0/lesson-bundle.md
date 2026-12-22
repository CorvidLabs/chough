# Lesson bundle: pin-specsync-6-6-0

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Pin-specsync-6-6-0
- **Kind**: Operations
- **Specs**: cli
- **Paths**: .agents/skills/chough-workflow/references/lifecycle.md, .agents/skills/chough-workflow/references/plan.md, .github/scripts/check-specsync-archive.py, .github/scripts/test-specsync-archive.py, .github/workflows/ci.yml, .specsync/config.toml, AGENTS.md, README.md, docs/ci.md, docs/cli.md, docs/exercises/feature-bug-loop.md, docs/integrations.md, docs/walkthrough.md, examples/feature-bug-loop.sh, skills/chough-workflow/references/lifecycle.md, skills/chough-workflow/references/plan.md, src/change.rs, src/ready.rs, src/skill.rs, tests/change.rs, tests/fixtures/skill-releases/manifest.json, tests/native.rs, tests/package.rs, tests/ready.rs, tests/skill_releases.rs, tests/stages.rs, changelog.d/2026-12-22-pin-specsync-6-6-0.md
- **Acceptance**: Every SpecSync pin in CI, scripts, docs, install hints and tests names 6.6.0 and its action commit.
- **Acceptance**: The full test suite passes with SpecSync 6.6.0.
- **Acceptance**: An untouched install of the 0.9.0 skill updates cleanly.

## Evidence

- Verification commit: `84adb6b4b8f01e1b1e1ac0e60da6f4a2974d22e7`
- Base commit: `3f1fd90d511562f29aa47f6496c876b604a4a586`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

SpecSync 6.6.0 is published with all release archives. It adds GDScript support, which CorvidLabs projects need, so Chough moves from 6.4.4. SpecSync 6.6.0 also refuses a declared path that does not exist yet (spec-sync #1199), which broke seven tests whose fixtures declare a folder before creating it.

## From the change's design.md

# Design

Version pin, docs and fixtures only. Nothing visual or architectural changes.

## From the change's testing.md

# Testing

- `cargo nextest run --locked` with SpecSync 6.6.0: 1,223 passed, 0 failed.
- `.github/scripts/test-specsync-archive.py`: 25 passed.
- `examples/feature-bug-loop.sh`: passed.
- `cargo clippy --locked --all-targets -- -D warnings` and `cargo fmt --check`: clean.

## Where these lessons go

- `specs/cli/cli.3md`
