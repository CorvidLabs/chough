## ADDED

### REQUIREMENT REQ-cli-093

Git paths in a subdirectory. In a project that lives in a subdirectory of its Git repository, every path Chough takes from Git SHALL be read as the project names it before it is compared with a declared path, one of Chough's records or a SpecSync folder, and every path Chough asks Git for at a commit SHALL be the project's own. A command there SHALL decide as it does for the same project at the top level of its repository, and at the top level nothing SHALL change. A file outside the project SHALL never be taken for one of the project's; where a command names such a file, it SHALL name it by a `../` path that works in a command run from the project. Trace: DRIVE-18.

Acceptance Criteria
- In a project in `app/`, `chough change ship` ships a change whose history is sound, and still refuses a change held both open and archived as `refused:corrupt-history`.
- `chough change check` there does not refuse for the change's declared files, its materialized specs or Chough's records, and still refuses for an uncommitted file elsewhere in the repository, naming it by its `../` path.
- `chough change ready` there does not name a file a declared path covers, and names one that none covers from the project. A file outside the project is not named.
- `chough gate list` there leaves the same records out of what changed as at the top level.
- `chough doctor` there reports a rewritten Timeline entry.
- With no pointer, `chough next` there finds the one open session its branch touched.
