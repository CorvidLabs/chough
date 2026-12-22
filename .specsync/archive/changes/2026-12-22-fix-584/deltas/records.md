## ADDED

### REQUIREMENT REQ-records-019

Committed records in a subdirectory. Whether Git holds a record at HEAD SHALL be asked for the record's path under the project, wherever the project is in its repository, so a migration and a removal count a committed record as committed in a subdirectory too. Trace: DRIVE-18.

Acceptance Criteria
- In a project in `app/`, a committed record whose bytes match HEAD counts as committed, and one that differs or was never committed does not.
