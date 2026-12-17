---
change: fix-approval-handoffs
artifact: plan
---

# Plan

## Approach

Cherry-pick the three reviewed autoresearch fixes (`69d15087`, `9ef5e688`, `afdf43f7`), replace plain substring matching in `src/stage.rs::decision_already_approved` with exact structured field-boundary matching (`note_matches_decision`), prevent duplicate `Next:` lines in `src/change.rs` on `new`/`answer`, add a superstring regression test in `tests/relay.rs`, and add the changelog fragment.

## Out of scope

Canonical spec modifications, README changes, or unrelated CLI subcommands.

## Steps

1. Cherry-pick `69d15087` (#476), `9ef5e688` (#475), and `afdf43f7` (#487).
2. Replace substring matching in `decision_already_approved` with exact structured field-boundary matching (`note_matches_decision`) and add a superstring regression test in `tests/relay.rs`.
3. Guard `teach_next` vs `teach_wrapped` in `src/change.rs` so `new`/`answer` emit a single `Next:` line.
4. Add `changelog.d/2026-12-17-fix-approval-handoffs.md`.
5. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and targeted integration tests.

## Risks

- Over-narrow note matching could miss valid relayed notes from `chough checkpoint --close-gate` or `chough change approve`; mitigated by matching both `relay_note` (`words=...; where=...`) and `approval_note` (`: "..." (...). Relayed and recorded by `) formats explicitly.

## Constraints consulted

- `specs/cli/cli.spec.md` (`REQ-cli-076`, single `Next:` line on `new`/`answer`).
- `specs/records/records.spec.md` (`REQ-records-008`, human identity resolution and relayed approval notes).
