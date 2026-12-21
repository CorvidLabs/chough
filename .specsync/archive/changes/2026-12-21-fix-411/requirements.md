---
change: fix-411
artifact: requirements
---

# Requirements

REQ-cli-059 is modified (`deltas/cli.md`): the corrupt-history refusal covers only the
shipping change's own id, and another change kept both ways in base..HEAD does not
refuse the ship. Everything else in REQ-cli-059 is unchanged.
