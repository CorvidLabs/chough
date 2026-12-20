---
id: 2026-12-20-fix-chough-544-when-a-relayed-approval-s-gate-close-drives-the
title: "Fix chough #544: when a relayed approval's gate close drives the…"
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-20
time: 2026-12-20T17:30:58Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-20-fix-544.md
  - .specsync/archive/changes/2026-12-20-fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve/
record: .chough/archive/sessions/2026-12-20-fix-544.md
actor:
  - terminal: t1x6
---
# Fix chough #544: when a relayed approval's gate close drives the…

Fix chough #544: when a relayed approval's gate close drives the native approve, the session Decisions line reads 'ran specsync change approve <change> as <actor>' — phrasing that reads like a direct native write in the human's name, the exact pattern the rules forbid, which triggered a High reviewer finding and re-confirmation demand.

Why: 0xLeif decided "Scope approval of fix-544 (relayed approval decisions read as passthrough, not direct approve)": "Approve scope (Recommended)" (pi chat 01a289c2-aa70-74fc-b05b-36f1490eb102, coordinator interview item…

Verified: Ran cargo test --locked --test checkpoint -- --exact a_gate_driven_native_approval_is_recorded_as_passthrough_with_the_relayed_claim_marker for TC-cli-relayed-approval-decision-passthrough-wording: passed (exit…

Read more: [the story](../../.chough/archive/sessions/2026-12-20-fix-544.md) · [the archived change](../../.specsync/archive/changes/2026-12-20-fix-544-relayed-approval-decisions-read-as-passthrough-not-direct-approve/)
