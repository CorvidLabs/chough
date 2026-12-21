---
id: 2026-12-21-attest-keygen-refuses-a-key-path-inside-a-repository-or-over
title: attest keygen refuses a key path inside a repository or over an…
type: journal
tags: [chough/journal, chough/shipped]
date: 2026-12-21
time: 2026-12-21T22:21:46Z
kind: shipped
links:
  - .chough/archive/sessions/2026-12-21-fix-568.md
  - .specsync/archive/changes/2026-12-21-fix-568/
record: .chough/archive/sessions/2026-12-21-fix-568.md
actor:
  - agent: claude-code
    terminal: t2gc
---
# attest keygen refuses a key path inside a repository or over an…

attest keygen refuses a key path inside a repository or over an existing key, and key seeds count as leaks (#568)

Why: 0xLeif decided "Implementation review of fix-568": "yes" (Claude Code session (hc t2gc), 2026-12-21, Leif's reply to the review request naming #568 (attest keygen refuses an existing key and a path inside a Git worktree, key seeds count as leaks, docs warning; list 396089d66b12, gate 1)); recorded by claude-code-t2gc; a relayed claim, not authenticated; ran specsync change review fix-568 as 0xLeif with verdict pass

Verified: Ran cargo test --locked --test attest -- --exact a_key_seed_is_refused_as_a_leak_and_redacted_under_redact for TC-records-key-seed-leak: passed (exit 0, tests run 1). - 70ea8400761b; limits: inherited environment variables were not recorded

Read more: [the story](../../.chough/archive/sessions/2026-12-21-fix-568.md) · [the archived change](../../.specsync/archive/changes/2026-12-21-fix-568/)
