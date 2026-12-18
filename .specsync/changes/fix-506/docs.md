---
change: fix-506
artifact: docs
---

# Docs

- `docs/cli.md`: `checkpoint --move-gate`, the `--drives`/`--holds` refusal, the
  `Stage lag:` line of `next`.
- `docs/architecture.md`: the `gate-moved` Timeline kind.
- `skills/chough-workflow/references/checkpoint.md` and `accept.md`, and their installed
  copies under `.agents/skills/`: open the review gate with `--holds accept`, and move a
  misplaced gate instead of withdrawing it.
- Changelog fragment `changelog.d/2026-12-18-fix-506.md`.

Added after the send-back of 2026-12-18 (Kyn: "Lets do it."):

- `src/skill.rs`: the released 0.6.2 to 0.6.7 digest of `references/checkpoint.md`
  joins `KNOWN_PREVIOUS`, so the skill reference can name `--move-gate`.
- `specs/cli/cli.spec.md`: `src/drift.rs` joins the module's `files:`.
- `tests/spec_split.rs`: new digests for REQ-history-002 and REQ-reporting-001.
