# Linux verify-lane leak false-positive fix

- 2026-12-13 — the Linux test container's uid-501 user is named `choughci`, not `dev`
  (REQ-cli-058, criterion DRIVE-22). The verify lane's `leaks` step used to fail on the
  repo's own case records because `dev` collided with the leak tests' example username;
  with the rename, `fledge run linux-verify` passes all 12 steps with
  `leaks findings: []`. Test-environment fix only — no product or leak-matcher change.