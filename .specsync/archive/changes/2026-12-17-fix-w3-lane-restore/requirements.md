---
change: fix-w3-lane-restore
artifact: requirements
---

# Requirements

No canonical spec changes are required (`--no-spec-change`). Existing requirements satisfied:

- `#384`: `chough pref set required-lane <lane>` validates that `<lane>` is defined in `fledge.toml`.
- `#384`: `chough next` at the `test` stage names the standing required lane as a runnable command.
- `REQ-cli-059`: `chough change --help` top-level docstring names `ship`.
- `#444`: `chough change ready` stale canonical finding offers restoring the approved base text from git history, naming the commit, without inner backticks for consistency with other `change ready` fix hints.
