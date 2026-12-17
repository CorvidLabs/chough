# Design: fix-488

1. In `src/sessions.rs`:
   - Change `archive()` to compute `let unheld = unheld_files(root, id)?;` after writing the story and moving screenshots, and call `remove_committed_except(root, &format!("{DIR}/{id}"), &unheld)?` instead of `remove_committed(...)`.
   - Harden `unheld_files(root, id)` so that under `.chough/sessions/<id>/evidence/`, every non-OS-metadata file is kept (unheld) unless it is either:
     a. a top-level `<stem>.md` file whose receipt is held by the archived story's `## Receipts`, or
     b. a top-level screenshot (`.png`, `.jpg`, `.jpeg`) not belonging to an unheld entry whose identical bytes already exist at `.chough/archive/sessions/<id>/<name>`.
2. In `src/evidence.rs`:
   - Extend `move_screenshots_at_finish()` to also handle `.jpeg` screenshots, matching `story_verified_lines()` and `doctor.rs`.
3. In `tests/sessions.rs`:
   - Add regression tests verifying that `session close` ingests unreferenced valid `evidence/*.md` files into `## Receipts` and `## What was verified`, moves `.jpeg` screenshots beside the story, and preserves + reports unheld files in `evidence/` (non-`.md` files and nested files) in `kept` rather than silently deleting them, and that `doctor --fix` also preserves them.
