---
change: fix-w3-lane-restore
artifact: context
---

# Context

Wave 3 autoresearch identified and GLM-reviewed five small CLI/usability fixes across `src/prefs.rs`, `src/stage.rs`, `src/main.rs`, and `src/ready.rs`:

1. `#384` (s1-F12, part a): `chough pref set required-lane <lane>` accepted arbitrary lane names even when `fledge.toml` does not define that lane.
2. `#384` (s1-F12, part b): `chough next` at the `test` stage did not surface the standing required lane as a directly runnable command.
3. `REQ-cli-059`: `chough change --help` top-level docstring omitted `ship`, reducing discoverability.
4. `#444`: When `chough change ready` finds a stale canonical spec file, it did not offer restoring the approved base text from git history with the commit SHA.
5. `#444` consistency: The stale canonical restore hint should drop inner backticks to match every other `chough change ready` fix hint.

These are implementation, CLI help, and test fixes against existing specifications; no canonical spec text changes.
