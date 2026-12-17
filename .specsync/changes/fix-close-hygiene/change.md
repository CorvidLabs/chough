---
id: fix-close-hygiene
state: verifying
type: bug_fix
base_commit: 8fb38fcd3470d3ad67b21eca995972519ca3df16
---

# Fix close hygiene

## Intent

fix close hygiene

## Affected Canonical Specs

- `cli`
- `records`
- `history`

## Acceptance Criteria

- Deferred librarian_index hint names chough library index (#490); session close marks withdrawn gates in archived story; session close names recorded native_change in report (#489); cargo fmt, clippy, and targeted tests pass.

## No-spec Rationale

Bug fixes aligning deferred librarian_index hint (#490), withdrawn-gate marking on session close, and native_change reporting on session close (#489) with existing contracts; no canonical spec changes.
