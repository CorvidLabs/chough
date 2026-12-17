---
id: fix-w3-finish-parity
state: verifying
type: feature
base_commit: f720b68f807e51db90dd53a40ca1ff5a803231d2
---

# Fix-w3-finish-parity

## Intent

fix-w3-finish-parity

## Affected Canonical Specs

- `history`
- `cli`

## Acceptance Criteria

- session finish writes the shipped journal post and deferred librarian hint, doctor --fix archives finished sessions through session finish's full path, session --help names finish, stages.md and its .agents mirror name session finish, and cargo fmt/clippy/targeted tests pass

## No-spec Rationale

Parity and discoverability fixes for existing #460 session finish behavior without changing canonical specs
