---
id: fix-doctor-hygiene
state: verifying
type: feature
base_commit: 7ead80cff74cd318dc9343759089c186de41e5af
---

# Fix-doctor-hygiene

## Intent

fix-doctor-hygiene

## Affected Canonical Specs

- `cli`
- `records`

## Acceptance Criteria

- Empty journal posts are reported by library index --check, doctor, and rebuild (#427); doctor names stale temp files by writer PID and --fix removes dead writers' (#385); doctor detects root code in ./ prefix, flow list, and CRLF files: styles without matching indented nested files: keys (#357); cargo fmt, clippy, and targeted tests pass.

## No-spec Rationale

Bug fixes to doctor, journal, and library diagnostics without changing canonical specs (#427, #385, #357).
