# Lesson bundle: no-open-chough-sessions

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: No-open-chough-sessions
- **Kind**: Operations
- **Paths**: .github/workflows/ci.yml, INTENT.md, docs/ci.md, fledge.toml, hi/drive.md, .github/scripts/chough-sessions.sh, .github/scripts/test-chough-sessions.sh, changelog.d/2026-12-22-no-open-chough-sessions.md
- **Acceptance**: Archive fails on a tip that tracks any file inside a folder under .chough/sessions/, and names each session and the command that finishes it.
- **Acceptance**: Archive passes when no such folder is tracked.
- **Acceptance**: The check fails when Git cannot list the files.

## Evidence

- Verification commit: `802dd6f6d72e59220d86ce3b35585bb0f9f09cd3`
- Base commit: `4c352d6d9bfd95c36bedcb09dbf8504d259c128e`
- Verified by: `specsync check (no spec in scope)`

## From the change's context.md

# Context

Eight finished sessions had merged to main because nothing checked for them (#587 removes them). DRIVE-30 is the wish in one sentence. SpecSync gets the same check.

## From the change's design.md

# Design

The script reads the Git index, not the disk, because only tracked files merge. It fails when Git fails.

## From the change's testing.md

# Testing

- `test-chough-sessions.sh`: no Chough, archived story only, untracked session, tracked session, leftover evidence, two sessions, and a folder that is not a repository.
- On main before #587, the script fails and names all 8 sessions.
- 67 docs, package and spec-split tests pass.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
