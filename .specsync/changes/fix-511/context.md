---
change: fix-511
artifact: context
---

# Context

An approved change that is already verifying sometimes turns out to need one more
path than it declared (issue #511, seen on #506). `chough change answer <id>
affected_paths …` refuses while the change is verifying (`expected draft`), and the
only native way back is `specsync change send-back --actor <human> --reason …`. The
chough-workflow skill tells agents not to run wrapped SpecSync steps directly, so an
agent has to stop and hand the human a raw command — the exact re-scoping decision
that should follow the same relay path as approval.

The issue's first suggested fix (pre-approval `chough change ready` advisories for
companion paths) shipped in v0.6.8 (#515). The second — wrapping send-back as a gate
decision closed with the human's words — is this change. The backlog scrub of
2026-12-21 (verified against main) names it as the remaining piece: "Wrapping
`specsync change send-back` as a Chough command / gate decision."

What a session picking this up needs to know:

- `chough change approve` (REQ-cli-071) is the pattern to follow: required relay
  fields (`--actor`, `--words`, `--where`), `refused:incomplete-relay` before
  SpecSync runs, leak and unshowable-argument checks (REQ-cli-057), actor resolution
  through the configured identity files (#475), the untracked direct-write baseline
  (REQ-cli-060), and byte-for-byte stdout/stderr/exit passthrough.
- `specsync change send-back <id> --actor <actor> --reason <reason>` (SpecSync
  6.6.0) takes no note flag, so the relay's fields ride inside the reason, in
  REQ-cli-071's grammar after a leading `reason=` field.
- Ruled out: a new `Drives` value or gate surface — the relay fields are the gate,
  exactly as they are for `chough change approve`; a parallel gate lifecycle would
  duplicate SpecSync state (DRIVE-20).