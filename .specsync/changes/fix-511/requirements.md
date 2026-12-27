---
change: fix-511
artifact: requirements
---

# Requirements

Adds one requirement, in `deltas/cli.md`:

- **REQ-cli-095** — Relayed send-back of an approved change.
  `chough change send-back <id> --actor <name> --words "<verbatim>" --where
  "<citation>" --reason "<the reason the approved scope is wrong>"` records a
  relayed human send-back by running `specsync change send-back <id> --actor
  <name> --reason "<reason>"`, with the reason carrying `reason=`, `relayed=`,
  `decided-by=`, `words=`, `where=` and `recorded-by=` in order (plus `note=` when
  given), refusing before SpecSync runs when any required relay field is missing or
  blank, and passing SpecSync's output and exit code through unchanged. Trace:
  CLI-5, DRIVE-20.

No existing requirement's text changes: `chough change approve` (REQ-cli-071),
`change check` (REQ-cli-057, REQ-cli-060) and the gate commands keep their current
behaviour.