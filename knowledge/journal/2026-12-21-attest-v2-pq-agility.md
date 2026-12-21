---
id: 2026-12-21-attest-v2-pq-agility
title: attest v2 pq agility
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T22:06:08Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-attest-v2-pq-agility.md
  - .specsync/archive/changes/2026-12-21-add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest/
record: .chough/archive/sessions/2026-12-21-attest-v2-pq-agility.md
actor:
  - terminal: t2fs
---
# attest v2 pq agility

attest v2 pq agility

Why: 0xLeif decided "Review add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest": "i approve" (Antigravity CLI session 2026-12-21); recorded by antigravity-lead; a relayed claim, not authenticated; ran specsync change review add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest as 0xLeif with verdict pass

Verified: tests/attest.rs (3/3 including hybrid ML-DSA-65, PQ tamper, downgrade protection, revocations.json, detached prepare/attach-sig), tests/docs.rs (23/23), tests/output_safety.rs (9/9), tests/package.rs (38/38), fmt, clippy passed

Read more: [the story](../../.chough/archive/sessions/2026-12-21-attest-v2-pq-agility.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-add-corvid-cap-v2-hybrid-ed25519-ml-dsa-65-pq-signing-and-detached-attach-sig-to-chough-attest/)
