---
change: fix-528
artifact: docs
---

# Docs

- `changelog.d/2026-12-19-fix-528.md`: the change's changelog fragment, in the
  house one-bullet style, naming the restore, the pass-through invariant and
  #528.
- The delta `deltas/cli.md` documents the behavior as REQ-cli-084, which
  SpecSync materializes into `specs/cli/requirements.md` at check time; no
  hand edit of requirement text.
- No README, `docs/` or skill change: `chough change check`'s flags, exit codes
  and stdout are unchanged, and the refusal text it adds is the command's own
  teaching output, consistent with the `Stage lag:` line precedent (REQ-cli-081).
