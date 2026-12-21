---
change: fix-561
artifact: design
---

# Design

- REQ-cli-065 (delta): every template's status is `supported`, the local one included;
  the local command stays a placeholder for the person's own local agent.
- `integrations/local/hc-template.md`: the description drops "(unqualified until
  #220)"; version 4 is appended to `templates.toml` with the new digest, and the entry's
  status becomes `supported`.
- `integrations/README.md` and `docs/integrations.md`: the status reads supported, citing
  #220; the placeholder note stays.
- `tests/integrations.rs`: every template must be `supported`.

Rejected: replacing the placeholder command with the Nemotron team's launcher, because
that is a team template, not one agent's command, and setups differ per machine.
