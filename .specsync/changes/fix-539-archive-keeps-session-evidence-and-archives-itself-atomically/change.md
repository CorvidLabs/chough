---
id: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
state: verifying
type: feature
base_commit: 5ce441e3a6c467b993f4edd043e0f9a2690ce300
---

# Fix-539: archive keeps session evidence and archives itself atomically

## Intent

fix-539: archive keeps session evidence and archives itself atomically

## Affected Canonical Specs

- `cli`
- `history`
- `records`

## Acceptance Criteria

- Archiving a session whose directory holds files beyond session.md carries them into the archive (archive/sessions/<id>/...) or refuses naming them, never silently deletes; doctor --fix prints every path it moves or deletes before doing it; an archive move is committed by chough itself in its own commit (or pending-marker) so no third-party auto-commit can capture it as a partial deletion; chough next routes to 'review the pending archive move' before any deletion happens; chough doctor --leaks flags an archived session that left unreferenced files behind

## No-spec Rationale

Not applicable
