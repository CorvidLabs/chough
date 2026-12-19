---
change: fix-530-and-532
artifact: context
---

# Context

Wave 1 of the Jackdaw process audit filed two open-output issues on `CorvidLabs/chough`
(2026-12-19):

1. **#530** — #476 rewrote the passed-through `specsync change answer` / `approve`
   hints (`teach_wrapped` in `src/change.rs`), but other passed-through native output
   still tells the agent to run wrapped steps directly, which the workflow calls a
   `direct-native-write` violation (DRIVE-21):
   - `chough change check <id> --no-commit` passes through `Next: run specsync change
     check <id> --commit if needed, then specsync change ship-status <id> (or ship
     <id>)` with no chough annotation.
   - A refused check passes through `... then re-run specsync change check <id>` with
     no annotation (`teach_wrapped` only ran on exit 0 and only scanned stdout).
   - `specsync change audit` suggests `cover them: specsync change new "<summary>"
     ...`. Chough never runs audit (it is a `fledge.toml` task running SpecSync
     directly), so that hint is outside Chough's passthrough; the reachable part of
     the same pattern is `wrapped_fix` in `src/ready.rs`, which rewrites only
     `answer`/`approve` in ready fix lines while REQ-cli-076 AC4 forbids chough-owned
     output recommending raw `specsync change new`/`status`/`check` where wrappers
     exist.

   Reproduced with the built binary and a stubbed specsync: a native hint naming
   `specsync change check`/`ship-status` in the check reply gets no stderr annotation,
   and a refused check passes through unannotated.

2. **#532** — the fork advisory (`Next: advisory, no gate reads it: if this plan
   forks, ... inbox add ...`) prints on every successful `plan -> build` advance
   (REQ-cli-078 AC2), whether or not the plan forks. The issue's "What happens"
   ("after `new`, `answer`, `check` and a refused `check`") does not reproduce on
   main or on any tagged release: the advisory has exactly one call site
   (`teach_worker_report` in `src/stage.rs`, the `plan -> build` success path) since
   #467 (v0.6.6+), and `chough change` write steps print `teach_next`/`teach_wrapped`
   only. The reproducible core is the unconditional print on every plan -> build,
   including re-advances after a session goes back to plan.

Constraints found while scoping:

- Chough has no fork signal: nothing in the session, the native change or the
  Timeline says whether a plan forks, so "only when the plan actually forks" is not
  implementable without a new convention. The issue's own suggestion ("once, when the
  plan names workers") and the dispatch's fallback ("once per plan") point at printing
  the advisory once; this change implements once per session, detected from the
  session's own Timeline (no new record shape).
- `specsync change ship-status` is an unwrapped step (workflow skill SKILL.md and
  references/lifecycle.md label it so); Chough has no `change ship-status` wrapper, so
  the annotation must not mislabel it as `ship` (substring trap) and must not invent a
  wrapper for it.
- Requirement text is never hand-edited: the REQ-cli-078 wording change rides in
  `deltas/cli.md` for the human's scope approval (Starling #55).
- #530 changes no requirement text: #476's annotation mechanism shipped without a REQ,
  and REQ-cli-076 AC4 already forbids the raw-step recommendations the extension
  removes.
