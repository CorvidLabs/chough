---
id: ephemeral-tmp-path-ignores-project-relative-tmp-folders
state: implementing
type: bug_fix
base_commit: 091fe723c20c14911e7a9cb285024a4586b6f174
---

# Ephemeral tmp path ignores project relative tmp folders

## Intent

ephemeral tmp path ignores project relative tmp folders

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough doctor's advisory ephemeral_tmp_path finding fires for an open session evidence file naming an absolute path under the system temp root (tmp at the filesystem root, or macOS's private tmp) and not for a project-relative path whose segments include a tmp folder, such as a tmp folder under the project or under target.

## No-spec Rationale

REQ-cli-079 already says a system temp directory path; the check now matches that wording
