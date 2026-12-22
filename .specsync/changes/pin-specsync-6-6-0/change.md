---
id: pin-specsync-6-6-0
state: verifying
type: operations
base_commit: 3f1fd90d511562f29aa47f6496c876b604a4a586
---

# Pin-specsync-6-6-0

## Intent

pin-specsync-6-6-0

## Affected Canonical Specs

- `cli`

## Acceptance Criteria

- Every SpecSync pin in CI, scripts, docs, install hints and tests names 6.6.0 and its action commit.
- The full test suite passes with SpecSync 6.6.0.
- An untouched install of the 0.9.0 skill updates cleanly.

## No-spec Rationale

Version pin, docs and test fixtures only; no Chough requirement or behavior changes.
