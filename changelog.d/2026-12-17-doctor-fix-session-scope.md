- `chough doctor --session <id>` (or `CHOUGH_SESSION`) now accepts an archived story
  and scopes the `finished_session` and `unfinished_archive` findings and fixes to that
  session, so a feature branch's `doctor --fix` no longer sweeps other sessions'
  folders; an unknown name refuses as `refused:session-not-found` (REQ-cli-080,
  DRIVE-17).
