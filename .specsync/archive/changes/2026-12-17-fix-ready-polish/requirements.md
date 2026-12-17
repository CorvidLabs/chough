---
change: fix-ready-polish
artifact: requirements
---

# Requirements

No canonical requirements are added or modified (`--no-spec-change`).

- `#483`: Case requirement owners must resolve against `specs/` folders so underscore module names are recognized as local rather than cross-module.
- `#484`: Workflow docs must specify that fragment dates use the session's UTC date, with mirrored skill copies and release fixture hashes kept in sync.
- `#486`: Native integration tests must skip cleanly with a clear explanation when `hi` is a `fledge` shim.
