---
change: fix-doctor-hygiene
artifact: context
---

# Context

Three related doctor, journal, and library hygiene issues were fixed and reviewed via autoresearch:
1. `#427`: Empty journal posts were not explicitly named by `library index --check`, `doctor`, or rebuild.
2. `#385`: Stale temp files left behind by `kill -9` were not attributed to their exact writer PID, and `doctor --fix` did not clean up dead writers' temp files.
3. `#357` (part 1): Root-code detection in `src/doctor.rs` did not handle every `files:` style SpecSync accepts (`./` prefix, flow list, CRLF), and should only treat non-indented `files:` lines as the top-level files block key so nested `files:` keys (e.g. under `coverage:`) do not falsely open the block.

This change cherry-picks the three reviewed commits (`90e1900d`, `922af79e`, `45842b61`), applies the top-level `!indent` polish in `src/doctor.rs`, adds the changelog fragment, and ships via the native `--no-spec-change` lifecycle.
