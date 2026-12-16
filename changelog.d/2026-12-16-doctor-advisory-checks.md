- `chough doctor` now reports two read-only advisory findings (never exiting 1
  and making no native reads): `placeholder_objective` for open sessions still
  holding the default placeholder objective, and `ephemeral_tmp_path` for open
  session evidence files referencing ephemeral system temp directories
  (REQ-cli-079, DRIVE-24).
