---
id: fix-511
state: draft
type: feature
base_commit: b2db74c667323276ce1c127f25b98371f8da0a8c
---

# Fix 511

## Intent

fix 511

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- chough change send-back runs specsync change send-back with the human as actor and a reason carrying the human's reason plus relayed, decided-by, words, where and recorded-by in order; it refuses before SpecSync runs without the actor, words, citation or reason; SpecSync's output and exit code pass through unchanged (#511)

## No-spec Rationale

Not applicable
