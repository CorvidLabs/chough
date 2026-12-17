---
id: 2026-12-17-fix-session-close-hygiene-489-490-withdrawn-gates
title: "Fix session close hygiene (#489, #490, withdrawn gates)"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-17
time: 2026-12-17T19:12:51Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-17-fix-close-hygiene.md
  - .specsync/archive/changes/2026-12-17-fix-close-hygiene/
record: .chough/archive/sessions/2026-12-17-fix-close-hygiene.md
actor:
  - terminal: t1x6
---
# Fix session close hygiene (#489, #490, withdrawn gates)

Cherry-picked three session-close hygiene fixes (#490 deferred librarian_index hint, withdrawn-gate marking on session close, and #489 native_change note in close report) with changelog fragment. Verified cargo fmt --check, cargo clippy --locked --all-targets -- -D warnings, and 125 targeted tests across journal, sessions, and doctor.

Read more: [the story](../../.chough/archive/sessions/2026-12-17-fix-close-hygiene.md) · [the archived change](../../.specsync/archive/changes/2026-12-17-fix-close-hygiene/)
