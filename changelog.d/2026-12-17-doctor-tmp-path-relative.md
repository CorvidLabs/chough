- `chough doctor`'s advisory `ephemeral_tmp_path` finding no longer reports a
  project-relative path that holds a `tmp` folder (such as one under the project or
  under `target`); only an absolute path under the system temp root counts
  (REQ-cli-079, DRIVE-24).
