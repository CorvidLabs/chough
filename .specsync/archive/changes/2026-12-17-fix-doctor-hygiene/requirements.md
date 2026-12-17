---
change: fix-doctor-hygiene
artifact: requirements
---

# Requirements

- `library index --check`, `doctor`, and rebuild must report empty journal posts by name (`#427`).
- `doctor` must identify stale temp files by their exact writer PID, and `doctor --fix` must remove stale temp files belonging to dead writers (`#385`).
- `doctor` root-code detection must parse `./` prefixed entries, flow-list `files:` entries, and CRLF line endings (`#357`), while only treating unindented `files:` lines as the top-level `files:` block key.
- No canonical specs change; changelog fragment added under `changelog.d/2026-12-17-fix-doctor-hygiene.md`.
