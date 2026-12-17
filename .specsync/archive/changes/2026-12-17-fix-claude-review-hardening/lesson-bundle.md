# Lesson bundle: fix-claude-review-hardening

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix-claude-review-hardening
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/skill.rs, src/stage.rs, src/checkpoint.rs, src/doctor.rs, src/ready.rs, tests/relay.rs, tests/doctor.rs, tests/ready.rs, changelog.d/2026-12-17-fix-claude-review-hardening.md
- **Acceptance**: All 5 Claude review findings fixed with regression tests, fmt/clippy/test suites green, chough doctor clean

## Evidence

- Verification commit: `53acdf954f62ccc39a2f570d5828cd3c403b4ab9`
- Base commit: `92d91f2b198c31ffec9e376b1f2894f1571057d6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

An independent Claude review of `CorvidLabs/chough` (`v0.6.6..92d91f2b`) identified five concrete code, upgrade, and security issues:

1. `src/skill.rs` omitted the `v0.6.6` SHA-256 digest of `references/stages.md` from `KNOWN_PREVIOUS` and lacked a `RELEASED_0_6_6` table, causing `chough skill update` to classify pristine `v0.6.6` installs as `edited`.
2. `src/stage.rs::decision_already_approved` matched any historical definition approval by note alone without checking supersession (latest approval), actor identity, or current delta digests.
3. `src/stage.rs::note_matches_decision` used an unanchored `note.contains(&gate_target)` fallback that could false-match quoted decision text.
4. `src/doctor.rs::pid_alive` cast `u32` to `libc::pid_t` without overflow checks (risking negative process-group probing), and `temp_pid` matched arbitrary `.name.<digits>.tmp` files instead of only Chough's `.index.md.<digits>.tmp` and `.feed.xml.<digits>.tmp`.
5. `src/ready.rs::requirement_owner` returned `None` when a requirement's module had no `specs/` folder, failing open instead of falling back to the parsed raw module name.

## From the change's design.md

# Design

No architectural or schema changes. Each fix tightens validation or bounds within its existing module (`skill`, `stage`, `checkpoint`, `doctor`, `ready`).

## From the change's testing.md

# Testing

- `cargo test --locked --bin chough` (including `every_released_file_the_bundle_replaces_is_known_previous` covering `RELEASED_0_6_6`, unit tests for `note_matches_decision` and `pid_alive`/`temp_pid`).
- `GIT_CONFIG_GLOBAL=/dev/null cargo test --locked --test skill_releases --test relay --test gates --test doctor --test ready --test sessions --test change`.
- `cargo fmt --check` and `cargo clippy --locked --all-targets -- -D warnings`.

## Where these lessons go

- `specs/cli/cli.3md`
