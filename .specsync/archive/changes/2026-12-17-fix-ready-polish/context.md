---
change: fix-ready-polish
artifact: context
---

# Context

Three reviewed autoresearch fixes are being cherry-picked onto `8fb38fcd` in a single clean PR:

1. `#483` (`36757646`): `ready.rs` resolved a case's `REQ-<module>-<n>` link by string split alone, causing underscore module folders (#397) to read as cross-module links. Sharing `evidence.rs`'s `requirement_module` `specs/` lookup fixes this.
2. `#484` (`5ccf9b07`): Document the changelog/fragment date rule as the session's UTC date across `AGENTS.md`, `skills/chough-workflow/references/stages.md`, `.agents/skills/chough-workflow/references/stages.md`, and update skill-release test expectations.
3. `#486` (`2b038b3d`): Skip the native test with a clear reason when `hi` is a `fledge` shim.

No canonical specs change; all three fixes refine implementation, documentation, and tests within existing requirements.
