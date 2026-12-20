---
change: fix-526
artifact: requirements
---

# Requirements

This change adds one requirement to the `cli` spec: REQ-cli-085, in `deltas/cli.md`.

REQ-cli-085, `chough change check <id>` refuses unrelated uncommitted files before SpecSync runs: with uncommitted changes outside the change's declared `affected_paths`, Chough's records under `.chough/`, the change's own SpecSync workspace and its materialized specs, the check refuses with exit 1 as `refused:unrelated-uncommitted`, names the files (bounded, total stated) and gives the `git stash push` (with `-u` for untracked) or commit-first command, with nothing written or committed on the refusal. Untracked files count; a change record or tree Chough cannot read is left to SpecSync's own check.

No existing requirement is modified: REQ-cli-057's pass-through of SpecSync's output and exit code is unchanged, because the refusal runs before SpecSync and SpecSync never runs on it.