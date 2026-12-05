---
change: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added
module: cli
---

# Delta — cli

## Added

### REQUIREMENT REQ-cli-073
Chough's delta requirement-ID resolution SHALL parse SpecSync's canonical
semantic-delta format exactly as SpecSync documents it (docs/HLD.md:882):
operation headings `## Added`, `## Modified` and `## Removed` (case-insensitive
match on the operation word) each contribute their `### REQUIREMENT <id>` items.
A delta written in SpecSync's canonical case SHALL therefore resolve requirement
links in `chough cases` and `chough evidence add` without a heading-case refusal.

#### Acceptance Criteria

- A delta using `## Added` with `### REQUIREMENT REQ-x` resolves a case linked
  to REQ-x (no "does not add or modify" refusal).
- A delta using the legacy `## ADDED` spelling still resolves.
- `chough cases run` and `chough evidence add --requirement` both accept the
  canonical case.
