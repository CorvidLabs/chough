# Lesson bundle: fix-539-archive-keeps-session-evidence-and-archives-itself-atomically

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-539: archive keeps session evidence and archives itself atomically
- **Kind**: Feature
- **Specs**: cli, history, records
- **Paths**: src/doctor.rs, src/leaks.rs, src/sessions.rs, src/session_md.rs, src/main.rs, tests/doctor.rs, tests/next.rs, tests/sessions.rs
- **Acceptance**: Archiving a session whose directory holds files beyond session.md carries them into the archive (archive/sessions/<id>/...) or refuses naming them, never silently deletes; doctor --fix prints every path it moves or deletes before doing it; an archive move is committed by chough itself in its own commit (or pending-marker) so no third-party auto-commit can capture it as a partial deletion; chough next routes to 'review the pending archive move' before any deletion happens; chough doctor --leaks flags an archived session that left unreferenced files behind

## Evidence

- Verification commit: `b675f5847721f90457c84a082afec7275ab11ba5`
- Base commit: `5ce441e3a6c467b993f4edd043e0f9a2690ce300`
- Verified by: `specsync check --spec cli --spec history --spec records`

## From the change's context.md

# Context

Source issue: chough #539 (C1 evidence loss verified: 20 files vanished; C2.1 auto-commit captured 24 deletions; C2.3 routing listed deletion after the fact). Key files to read first: src/doctor.rs, src/session.rs, src/next.rs. This change touches the approval-adjacent record machinery but NOT the relay wording (that is fix-544, separately scoped). #539 was also the reason the orchestrator held a doctor --fix Run-line all through wave-2 batch 1.

## From the change's design.md

# Design decisions

- Move-not-delete is the default; the flat .md form remains only for session.md-only directories (no new formats; archive stays greppable).
- Self-recording via chough's own commit keeps the invariant "no third-party auto-commit sees a half-done archive"; the pending-marker is the no-git fallback and is what next routes on.
- doctor --leaks gets the cheapest sufficient integrity check: any path under .chough/sessions/ not referenced by the archive index and not part of an open session is named.

## From the change's testing.md

# Testing

Canonical lane: `cargo test --locked` (repo testing spec pins unit + integration targets).

| Case | Target | Evidence |
|------|--------|----------|
| TC-cli-archive-keeps-evidence | tests/sessions.rs | pending |
| TC-cli-archive-self-recording | tests/sessions.rs | pending |
| TC-cli-doctor-fix-lists-moves | tests/doctor.rs | pending |
| TC-cli-next-pending-archive-review | tests/doctor.rs | pending |
| TC-cli-leaks-names-unreferenced | tests/doctor.rs | pending |

Red-first required for each bound case before implementation.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
- `specs/records/context.md`
