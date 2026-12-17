---
change: fix-claude-review-hardening
artifact: context
---

# Context

An independent Claude review of `CorvidLabs/chough` (`v0.6.6..92d91f2b`) identified five concrete code, upgrade, and security issues:

1. `src/skill.rs` omitted the `v0.6.6` SHA-256 digest of `references/stages.md` from `KNOWN_PREVIOUS` and lacked a `RELEASED_0_6_6` table, causing `chough skill update` to classify pristine `v0.6.6` installs as `edited`.
2. `src/stage.rs::decision_already_approved` matched any historical definition approval by note alone without checking supersession (latest approval), actor identity, or current delta digests.
3. `src/stage.rs::note_matches_decision` used an unanchored `note.contains(&gate_target)` fallback that could false-match quoted decision text.
4. `src/doctor.rs::pid_alive` cast `u32` to `libc::pid_t` without overflow checks (risking negative process-group probing), and `temp_pid` matched arbitrary `.name.<digits>.tmp` files instead of only Chough's `.index.md.<digits>.tmp` and `.feed.xml.<digits>.tmp`.
5. `src/ready.rs::requirement_owner` returned `None` when a requirement's module had no `specs/` folder, failing open instead of falling back to the parsed raw module name.
