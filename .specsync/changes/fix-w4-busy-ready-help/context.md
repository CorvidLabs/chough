---
change: fix-w4-busy-ready-help
artifact: context
---

# Context

Wave 4 autoresearch identified and fixed 9 agent-friction and CLI polish items on `CorvidLabs/chough` (Refs #352):

1. Busy refusals for bug/journal writers, `pref set/unset`, `migrate --apply`, `doctor --fix`, and `session new/use` now name their actual write targets rather than a session checkpoint.
2. Test-stage advice says "this work" when no native change is recorded.
3. `change ready` exempts SpecSync 6.4.x init/adopt baseline files.
4. `cases check` missing-field refusals point at the skill's `cases.toml` template (plus GLM F2 doc-comment placement polish in `tests/cases.rs`).
5. CLI help sweep completes documentation for `consent grant/revoke`, `pref unset`, `bug search/show/report/merge`, `cases select`, and `context/init/next/status/timing/checkpoint` flags.

This change cherry-picks the 9 GLM-approved commits cleanly onto `main` (`9ca0273e`) with no canonical spec changes.
