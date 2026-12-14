## Added

### REQUIREMENT REQ-cli-ready-bootstrap-1

chough change ready SHALL NOT report chough-owned bootstrap paths (the skill bundle
under .agents, chough records under .chough, the .specsync baseline files, hi/ intent
files, INTENT.md, knowledge/ scaffolding, .gitattributes) as outside a change's declared
paths; genuinely undeclared product paths are still reported with a correct fix line.

#### Acceptance Criteria

- AC1: a fresh-init-shaped tree yields no bootstrap findings in chough change ready.
- AC2: an undeclared product path is still reported; the fix line stays complete.
- AC3: red-first tests pin both.

#### Source

Bug 2026-12-14-affected-paths-bootstrap-loop; dogfood runs 1-2 (2026-12-14); Leif's
standing direction (dogfood chough on itself, observe and improve).
