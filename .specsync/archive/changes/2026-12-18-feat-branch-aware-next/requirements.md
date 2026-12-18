# Requirements

- Extend `REQ-cli-037` active session resolution in `src/sessions.rs` without breaking any existing behavior when `--session` or `CHOUGH_SESSION` is set, when `.chough/local/active-session` is set, or when 0 or 1 open unfinished sessions exist.
- When no pointer is set and more than one open unfinished session exists:
  - Resolve the default branch ref (`origin/HEAD` -> `origin/main` -> `origin/master` -> `main` -> `master`), skipping branch-aware lookup if not in a git repo or if `HEAD` is on the default branch.
  - Find `merge-base` between `HEAD` and the default branch ref.
  - Collect session IDs under `.chough/sessions/` touched in `merge-base..HEAD` plus uncommitted tracked and untracked files under `.chough/sessions/` in the working tree.
  - Intersect with currently open unfinished sessions. If exactly one matches, select it automatically.
  - If 0 or more than 1 match, fall back to the exact existing refusal message.
- Note branch-based pickup in `chough next` JSON and text output only when resolved from a branch, keeping all existing output contracts intact.
