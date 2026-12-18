# Lesson bundle: fix-506

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 506
- **Kind**: BugFix
- **Specs**: cli, history, reporting
- **Paths**: src/checkpoint.rs, src/stage.rs, src/timing.rs, src/change.rs, src/main.rs, src/drift.rs, src/history.rs, tests/checkpoint.rs, tests/gates.rs, tests/change.rs, tests/history.rs, tests/cli.rs, docs/cli.md, docs/architecture.md, skills/chough-workflow/references/checkpoint.md, skills/chough-workflow/references/accept.md, .agents/skills/chough-workflow/references/checkpoint.md, .agents/skills/chough-workflow/references/accept.md, changelog.d/2026-12-18-fix-506.md, .chough/cases/cli.gate-move.cases.toml, tests/spec_split.rs, specs/cli/cli.spec.md, src/skill.rs, specs/cli/history/fix-506.md, specs/cli/requirements.md, specs/history/history/fix-506.md, specs/history/requirements.md, specs/reporting/history/fix-506.md, specs/reporting/requirements.md
- **Acceptance**: A session whose native change is approved, implementing or verifying while its stage lags behind is told so by chough change approve, chough change check and chough next, naming the stage advance or the gate to move; checkpoint --awaiting-human with --drives approve or review refuses without --holds when the current stage is not plan or accept respectively; checkpoint --move-gate re-homes an open gate to another stage and native step without closing it, logged as a gate-moved Timeline entry; the issue's repro gets out with --move-gate and stage advance and no withdrawal

## Evidence

- Verification commit: `9e8bfb58c04d6286de064547ac3fdad412bbf93d`
- Base commit: `1d0f3179ddf15ac24b9fd1218ad44e7630109c3e`
- Verified by: `specsync check --spec cli --spec history --spec reporting`

## From the change's context.md

# Context

Issue #506, seen in a downstream repo on chough 0.6.5: an agent built, approved and
verified a change without ever running `chough stage advance`, so the session stayed at
intent. Every gate it opened defaulted to `holds: intent`, `drives: none`. Advance and
ship refuse while that gate is open, and the only exit was withdrawing the gate with
`--clear-awaiting-human`, which Claude Code's auto mode blocks as undermining oversight.
Reproduced on main at 1d0f3179 with the issue's scratch-repo steps.

Scope, decided by Kyn on 2026-12-18 ("Topo." to fixes 1+2+3, fix 4 split out): warn on
native/stage lag (fix 1), refuse a `--drives` whose stage default disagrees without an
explicit `--holds` (fix 2, narrow: flags only, never the gate text), and add
`checkpoint --move-gate` (fix 3). Fix 4, logging a withdrawal as `gate-withdrawn`, is
#508. The warning never advances the stage on its own: an automatic advance would skip
the stage's own checks and gates.

## From the change's design.md

# Design

- **`--move-gate` (src/checkpoint.rs):** a new `checkpoint` flag taking the gate text;
  `--holds` is required with it and `--drives` defaults to `Drives::default_for` of the
  new stage. It rewrites the gate's `GateMeta` in place, keeps it in `awaiting_human`,
  and queues one `gate-moved` Timeline entry with `holds` and `drives`. Conflicts with
  `--awaiting-human`, `--clear-awaiting-human` and `--close-gate`.
- **Timeline kind `gate-moved` (src/stage.rs, src/timing.rs):** accepted by `is_kind`,
  allowed to carry `holds`/`drives`, skipped by timing like `correction`, so a gate's
  waiting time still runs from its `gate-opened` to its `gate-closed`. A new kind rather
  than a second `gate-opened`: timing reads a second open as "cleared without a record".
- **`refused:gate-holds-unstated` (src/checkpoint.rs):** checked before anything is
  written, only when `--drives` is given without `--holds` and disagrees with the
  current stage's step.
- **Stage lag (new src/drift.rs):** one pure function from native state, current stage
  and open gates to an optional note; `next` uses the status it already read, and
  `change approve`/`check` read status once after a successful native step and print
  the note on stderr. It never writes.

## From the change's testing.md

# Testing

- Integration tests through the built binary: the issue's repro (gate at intent moved
  to accept, then `stage advance --to accept` applies), byte-identical refusals for a
  bad `--move-gate` and for `--drives review` without `--holds`, a `gate-moved` entry
  and no `gate-closed` in the Timeline, and `chough timing` still pairing the gate.
- Stage lag: unit tests of `src/drift.rs` for each native state and stage, and `next`
  with a stub SpecSync reporting `approved` and `verifying`.
- `chough cases run` for `.chough/cases/cli.gate-move.cases.toml`.

## Where these lessons go

- `specs/cli/cli.3md`
- `specs/history/context.md`
- `specs/reporting/context.md`
