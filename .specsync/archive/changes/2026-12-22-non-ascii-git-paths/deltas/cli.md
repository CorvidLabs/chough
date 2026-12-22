## ADDED

### REQUIREMENT REQ-cli-094

File names as they are on disk. A gate summary and the evidence snapshot SHALL read each file name Git lists as it is on disk, whatever characters it holds, before comparing it with one of Chough's records or the project's folder and before showing it. A renamed file SHALL be shown by its old and new names. Trace: DRIVE-18.

Acceptance Criteria
- `chough gate list` names `src/café.txt` as written, leaves out a journal post whose name has an accent, and shows a rename as `src/moved from.txt => src/moved to.txt`, both at the top level and in a project in `app/`.
- In a project in `app/`, an uncommitted edit to a file whose name has an accent or a space makes the evidence snapshot dirty.
