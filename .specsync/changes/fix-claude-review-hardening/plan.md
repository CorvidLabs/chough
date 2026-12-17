---
change: fix-claude-review-hardening
artifact: plan
---

# Plan

## Approach

Fix all five findings from the Claude review with targeted code changes and regression tests:

1. Add `v0.6.6` `references/stages.md` digest to `KNOWN_PREVIOUS`, add `RELEASED_0_6_6`, and extend `every_released_file_the_bundle_replaces_is_known_previous` in `src/skill.rs`.
2. Tighten `decision_already_approved` in `src/stage.rs` (and pass actor from `src/checkpoint.rs`) to verify the latest definition approval, matching actor, matching current delta digests, and matching note; add regression test in `tests/relay.rs`.
3. Anchor `note_matches_decision` fallback in `src/stage.rs` to the structured `approval_note` prefix/format.
4. Bound `pid_alive` with `libc::pid_t::try_from(pid)` (treating overflow as alive) and restrict `temp_pid` to `.index.md.<digits>.tmp` and `.feed.xml.<digits>.tmp` in `src/doctor.rs`; add regression tests in `tests/doctor.rs`.
5. Restore raw module fallback in `src/ready.rs::requirement_owner` when `requirement_module` returns `None`; add regression test in `tests/ready.rs`.

## Out of scope

- Canonical spec modifications or unrelated refactors.

## Steps

1. Update `src/skill.rs` with `v0.6.6` digest and `RELEASED_0_6_6` table.
2. Tighten `src/stage.rs::decision_already_approved`, `note_matches_decision`, and `src/checkpoint.rs` caller.
3. Harden `src/doctor.rs::pid_alive` and `temp_pid`.
4. Fix `src/ready.rs::requirement_owner` fallback.
5. Add regression tests in `tests/relay.rs`, `tests/doctor.rs`, `tests/ready.rs` and unit tests.
6. Add `changelog.d/2026-12-17-fix-claude-review-hardening.md`.
7. Run `cargo fmt`, `cargo clippy`, and test suites.

## Risks

Low: all fixes tighten existing checks and are covered by targeted regression tests.

## Constraints consulted

- Chough-first workflow and SpecSync `--no-spec-change` lifecycle.
