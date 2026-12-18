---
id: fix-508-withdrawn-gate
state: verifying
type: bug_fix
base_commit: ec22503441e242bb6118c567fb3f561e8aff0ce0
---

# Fix-508-withdrawn-gate

## Intent

fix-508-withdrawn-gate

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- chough checkpoint --clear-awaiting-human marks every gate-closed Timeline entry with (withdrawn) and a withdrawn field and records no relayed_by; timing and round-trip parsing continue to pair withdrawn gates cleanly

## No-spec Rationale

Bug fix aligning --clear-awaiting-human gate-closed Timeline entries with existing withdrawn gate closure semantics (#508)
