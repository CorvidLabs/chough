---
change: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically
artifact: plan
---

# Plan

## Approach

Carry-or-refuse archiving in the history module (whole-directory move to
archive/sessions/<id>/ unless the directory holds only session.md), a
self-recording step (chough's own commit or a pending-marker under
.chough/archive/), pending-move routing as session next-action state
(records), and integrity surfaces in the cli module (doctor --fix listing,
doctor --leaks unreferenced-file check, next routing instruction).

## Steps

1. Map today's deletion sites: src/sessions.rs archiving, src/doctor.rs --fix (read-only).
2. history: implement carry-or-refuse + move + self-recording commit/pending-marker (REQ-history-017).
3. records: pending-move next-action state (REQ-records-017) in src/session_md.rs.
4. cli: doctor --fix per-path listing, doctor --leaks unreferenced check, next routing text (REQ-cli-089) in src/doctor.rs, src/main.rs dispatch.
5. Red-first tests bound in the cases file (tests/sessions.rs, tests/doctor.rs, tests/next.rs).
6. Green lane: cargo test --locked, fmt, clippy; chough cases check; change check --commit; ready exit 0.

## Out of scope

- Third-party auto-commit conventions outside chough (fledge #551 family).
- #392 (1 MiB archive cap) and C3's --session scoping help text unless trivially adjacent.
- Any change to REQ-history-016/REQ-records-016 existing text.

## Risks

- Move semantics must preserve tracked-file status (git mv-equivalent) so history stays intact.
- The self-recording commit must not sweep unrelated dirty files (stage only the moved paths).
- doctor --leaks false positives on large trees: keep the check to .chough/sessions/ vs archive index only.

## Constraints consulted

KNOW-24 (Chough owns every file in .chough with archive/delete rules),
KNOW-30 (archived session story path — extended, not replaced),
KNOW-31/KNOW-33 (links never copies; no duplication).
