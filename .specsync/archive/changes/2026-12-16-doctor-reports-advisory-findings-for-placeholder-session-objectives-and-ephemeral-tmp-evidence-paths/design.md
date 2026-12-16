---
change: doctor-reports-advisory-findings-for-placeholder-session-objectives-and-ephemeral-tmp-evidence-paths
artifact: design
---

# Design

In `src/doctor.rs`:
- `placeholder_objective_findings(root)`: iterates `sessions::open_ids(root)` (skipping any whose archived story already exists), reads each session, and emits an advisory `Kind::PlaceholderObjective` finding when `session.objective.trim() == sessions::DEFAULT_OBJECTIVE`.
- `ephemeral_tmp_path_findings(root)`: iterates open sessions' `evidence/*.md` files (bounded read via `fs::read_to_string`) and emits an advisory `Kind::EphemeralTmpPath` finding when the file contains an ephemeral system temp prefix (`tmp` root or macOS private `tmp` root).
- Both are included in `apply_fix`'s advisory no-op arm alongside `Kind::RelayedApprovals`, so `chough doctor` exits 0 when only advisory findings exist and `chough doctor --fix` leaves records untouched.
