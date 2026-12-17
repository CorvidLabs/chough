---
change: fix-ready-polish
artifact: design
---

# Design

- `#483`: Share `evidence::requirement_module`'s `specs/` directory lookup from `ready::requirement_owner` instead of splitting `REQ-<module>-<n>` on hyphens/underscores alone.
- `#484`: Keep `skills/chough-workflow/references/stages.md` and `.agents/skills/chough-workflow/references/stages.md` identical and update the release manifest hash fixture accordingly.
- `#486`: Detect when `hi` is a `fledge` shim in `tests/native.rs` and print a clear skip reason.
