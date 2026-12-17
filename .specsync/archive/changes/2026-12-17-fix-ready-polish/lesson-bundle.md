# Lesson bundle: fix-ready-polish

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-ready-polish
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/evidence.rs, src/ready.rs, tests/ready.rs, .agents/skills/chough-workflow/references/stages.md, AGENTS.md, skills/chough-workflow/references/stages.md, tests/fixtures/skill-releases/manifest.json, tests/skill_releases.rs, tests/native.rs, changelog.d/2026-12-17-fix-ready-polish.md
- **Acceptance**: Underscore module requirement owners resolve against specs/ (#483), fragment date rule is documented as the session's UTC date (#484), native test skips with a clear reason when hi is a fledge shim (#486), and fmt/clippy/targeted tests/chough doctor pass.

## Evidence

- Verification commit: `1c8cf6177d486759f44e2d234e7e623c41d47f46`
- Base commit: `8fb38fcd3470d3ad67b21eca995972519ca3df16`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

Three reviewed autoresearch fixes are being cherry-picked onto `8fb38fcd` in a single clean PR:

1. `#483` (`36757646`): `ready.rs` resolved a case's `REQ-<module>-<n>` link by string split alone, causing underscore module folders (#397) to read as cross-module links. Sharing `evidence.rs`'s `requirement_module` `specs/` lookup fixes this.
2. `#484` (`5ccf9b07`): Document the changelog/fragment date rule as the session's UTC date across `AGENTS.md`, `skills/chough-workflow/references/stages.md`, `.agents/skills/chough-workflow/references/stages.md`, and update skill-release test expectations.
3. `#486` (`2b038b3d`): Skip the native test with a clear reason when `hi` is a `fledge` shim.

No canonical specs change; all three fixes refine implementation, documentation, and tests within existing requirements.

## From the change's design.md

# Design

- `#483`: Share `evidence::requirement_module`'s `specs/` directory lookup from `ready::requirement_owner` instead of splitting `REQ-<module>-<n>` on hyphens/underscores alone.
- `#484`: Keep `skills/chough-workflow/references/stages.md` and `.agents/skills/chough-workflow/references/stages.md` identical and update the release manifest hash fixture accordingly.
- `#486`: Detect when `hi` is a `fledge` shim in `tests/native.rs` and print a clear skip reason.

## From the change's testing.md

# Testing

- `cargo fmt --check`
- `cargo clippy --locked --all-targets -- -D warnings`
- `cargo test --locked --test ready --test evidence --test docs --test native`
- `cargo test --locked --test skill_releases` (verifies `#484` fixture hash sync)
- `chough doctor` exits 0 after archiving and cleaning up the session folder.

## Where these lessons go

- `specs/cli/cli.3md`
