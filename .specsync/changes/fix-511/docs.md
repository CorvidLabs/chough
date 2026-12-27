---
change: fix-511
artifact: docs
---

# Docs

- `docs/cli.md`: add `send-back` to the `change new|answer|check|status|ready|approve|ship|audit`
  step row and describe it as the relayed send-back of an approved change; add the
  `chough change send-back …` row to the relay-command table with the composed
  reason's grammar; add `send-back` to the list of steps that write the untracked
  direct-write baseline; note that it records a relayed human send-back so an agent
  never needs a direct `specsync change send-back` call.
- Changelog fragment `changelog.d/2026-12-27-fix-511.md`: the new wrapper, what it
  carries, and the issue it closes (#511).
- The captured intent is CLI-5 in `hi/cli.md`.