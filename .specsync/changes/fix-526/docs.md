---
change: fix-526
artifact: docs
---

# Docs

No documentation file changes ship in this wave-1 slice; the task names the code, its tests, the changelog fragment and the native records only.

- `docs/cli.md`'s command table maps `chough change check <id>` to `specsync change check <id> --commit`, which stays the step the command runs; the new preflight refusal happens before that step and is recorded as REQ-cli-083.
- The refusal is self-documenting: it names the files, gives the `git stash push` or commit-first command and the check to run again.
- `changelog.d/2026-12-19-fix-526.md` records the behavior change for the next release's assembled changelog.
- A `docs/cli.md` sentence on the preflight is left to the reviewer or a follow-up change.