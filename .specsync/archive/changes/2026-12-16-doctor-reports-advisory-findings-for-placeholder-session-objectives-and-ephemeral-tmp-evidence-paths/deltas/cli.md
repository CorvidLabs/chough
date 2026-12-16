## Added

### REQUIREMENT REQ-cli-079

Advisory doctor checks for placeholder session objectives and ephemeral temp evidence paths. `chough doctor` SHALL report an advisory `placeholder_objective` finding for each open session whose objective is still the default placeholder (`Describe the current objective before beginning work.`), naming the session ID and pointing to `chough checkpoint --session <id> --objective "<outcome>"`, so placeholder text does not leak into journal post filenames at closeout. `chough doctor` SHALL also report an advisory `ephemeral_tmp_path` finding for each open session evidence file whose text references an ephemeral system temp directory path, naming the evidence file and advising that durable reports and evidence belong in a git-tracked path or vault rather than a temp directory subject to OS cleanup. Both findings SHALL be advisory, SHALL never make `chough doctor` exit 1, SHALL change no record on `--fix`, and SHALL make no native read. A clean tree with real objectives and no temp-path evidence references SHALL report neither finding. Trace: DRIVE-24.

#### Acceptance Criteria

- An open session with the default placeholder objective produces an advisory `placeholder_objective` finding naming that session ID, and `chough doctor` still exits 0.
- An open session evidence file referencing an ephemeral system temp directory path produces an advisory `ephemeral_tmp_path` finding naming that file, and `chough doctor` still exits 0.
- Neither finding modifies files under `chough doctor --fix` or makes a native read, and a clean tree reports neither finding.
