- `chough session new` now warns on standard error when it flips the active
  session pointer away from another open session (naming the previous and new
  session IDs and pointing other shells at `--session` / `CHOUGH_SESSION`), and
  includes `"previous": "<old>"` in its JSON output (REQ-history-006, DRIVE-3).
