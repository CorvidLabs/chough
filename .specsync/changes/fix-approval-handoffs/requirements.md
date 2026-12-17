---
change: fix-approval-handoffs
artifact: requirements
---

# Requirements

- `#476`: Annotate native `specsync change answer`/`approve` handoffs on stderr with `chough change` commands without modifying stdout or emitting duplicate `Next:` lines on `new`/`answer`.
- `#475`: Resolve `--actor` in `chough change approve` through the configured human identity table (`humans::resolve`).
- `#487`: Skip running a duplicate native approve on gate close when the ledger already holds a `definition` approval whose structured note matches the exact `(words, place)` decision on field boundaries.
- Canonical specs do not change (`--no-spec-change`).
