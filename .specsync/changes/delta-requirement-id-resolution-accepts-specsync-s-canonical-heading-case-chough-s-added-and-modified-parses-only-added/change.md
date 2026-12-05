---
id: delta-requirement-id-resolution-accepts-specsync-s-canonical-heading-case-chough-s-added-and-modified-parses-only-added
state: verifying
type: bug_fix
base_commit: 1eafa7889fe2a8f3b86ebb4cbe50ccb0e7686b16
---

# Delta requirement-ID resolution accepts SpecSync's canonical heading case: chough's added_and_modified parses only ## ADDED/## MODIFIED while specsync's documented semantic delta format is ## Added/## Modified (docs/HLD.md:882), so a canonical delta's added requirement fails requirement-link validation in cases and evidence (seen live in tob REQ-core-50: 'its core delta does not add or modify REQ-core-50')

## Intent

delta requirement-ID resolution accepts SpecSync's canonical heading case: chough's added_and_modified parses only ## ADDED/## MODIFIED while specsync's documented semantic delta format is ## Added/## Modified (docs/HLD.md:882), so a canonical delta's added requirement fails requirement-link validation in cases and evidence (seen live in tob REQ-core-50: 'its core delta does not add or modify REQ-core-50')

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- a canonical ## Added delta resolves case/evidence requirement links; legacy ## ADDED still resolves; cargo test green; the tob REQ-core-50 scenario validates

## No-spec Rationale

Not applicable
