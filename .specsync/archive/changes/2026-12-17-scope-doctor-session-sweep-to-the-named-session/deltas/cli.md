## Added

### REQUIREMENT REQ-cli-080

Session-scoped doctor sweep. When `--session` or `CHOUGH_SESSION` names a session for `chough doctor`, the name SHALL resolve to an open session or to an archived story, by ID, alias or bare slug, and `chough doctor` SHALL report and, with `--fix`, fix the `finished_session` and `unfinished_archive` findings of that session only, so a feature branch finishing its own session never removes or archives another session's folder, such as one a merge from main brought in. An open session named this way SHALL stay pinned as REQ-cli-037 describes. Every other finding SHALL stay repository-wide. Without a session named, the sweep SHALL be unchanged. A name that is neither an open session nor an archived story SHALL be refused, and nothing SHALL be written. Trace: DRIVE-17, DRIVE-3.

#### Acceptance Criteria

- With two archived sessions whose folders still hold committed files, `chough doctor --fix --session <one>` removes that session's folder and leaves the other's, and reports no `unfinished_archive` finding for the other.
- `chough doctor --fix --session <id>` accepts the ID of an archived story, which an open-session pin would refuse.
- Without `--session`, `chough doctor --fix` still finishes every unfinished archive.
- A `--session` name that is neither an open session nor an archived story is refused and nothing is written.
