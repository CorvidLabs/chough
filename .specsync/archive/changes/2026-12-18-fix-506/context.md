---
change: fix-506
artifact: context
---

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
