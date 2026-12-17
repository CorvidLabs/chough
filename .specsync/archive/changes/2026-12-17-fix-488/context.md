# Context: fix-488

CorvidLabs/chough#488 reports that `chough session close` can remove tracked files under `.chough/sessions/<id>/evidence/` without recording them in `.chough/archive/sessions/<id>.md` or preserving/reporting them as kept files, violating REQ-history-006 and REQ-history-012 ("never silently drop").

Root cause analysis:
1. `sessions::archive()` calls `remove_committed(root, &format!("{DIR}/{id}"))` unconditionally after writing the story, without calling `unheld_files(root, id)` (unlike `doctor --fix` which calls `remove_committed_except` with `unheld_files`).
2. `sessions::unheld_files()` only marks files matching `unheld_ids` (top-level `*.md` entries that failed receipt matching), so any non-`.md` non-screenshot file in `evidence/`, any file in a subdirectory of `evidence/`, or any screenshot not moved beside the story is treated as deletable rather than kept.
3. `evidence::move_screenshots_at_finish()` only moves `.png` and `.jpg` files, omitting `.jpeg` even though `story_verified_lines()` and `doctor.rs` treat `.jpeg` as a screenshot.
4. Valid top-level `evidence/*.md` files (even when unreferenced in `session.md`) are already ingested into `## Receipts` and `## What was verified` by `receipts_of()` + `story_verified_lines()`, and need an explicit regression test pinning that behavior.
