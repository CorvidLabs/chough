---
change: fix-531
artifact: requirements
---

# Requirements

Adds REQ-cli-086 (Audit attribution) to the `cli` module, via the semantic delta
`deltas/cli.md`. No existing requirement changes text.

REQ-cli-086 covers:

- `chough change audit` wrapping `specsync change audit` with SpecSync's own
  output and exit code kept unchanged, plus an attribution block;
- findings of changes other than the session's native change labeled with the
  owning change id and a `not yours` marker, advising wait-or-ask;
- the session's own findings marked as this session's with the chough wrapper fix
  command;
- path-coverage findings attributed per declaring change, unknown paths
  unattributed;
- the verify lane's `audit` task running the wrapper;
- `chough next` and `chough doctor` giving the same attribution when another
  change is open, doctor's being advisory and never failing the run;
- unchanged output and exit codes when no other change is open or the audit is
  clean.

Trace: DRIVE-20, DRIVE-17, CLI-4.