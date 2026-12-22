## ADDED

### REQUIREMENT REQ-history-018

Finishing an archive in a subdirectory. In a project that lives in a subdirectory of its Git repository, Chough SHALL look for a story, a session file and a journal post at HEAD under the project, so an archived session whose files are committed is finished there as it is at the top level. Trace: DRIVE-18.

Acceptance Criteria
- In a project in `app/`, the commit command that `chough doctor` names for an unfinished archive works when run from the project, and `chough doctor --fix` then removes the session's folder.
