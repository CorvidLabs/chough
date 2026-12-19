# Lesson bundle: fix-530-and-532

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 530 and 532
- **Kind**: BugFix
- **Specs**: cli
- **Paths**: src/change.rs, src/stage.rs, src/ready.rs, tests/change.rs, tests/stages.rs, tests/ready.rs, changelog.d/2026-12-19-fix-530-and-532.md
- **Acceptance**: Passed-through native hints that name wrapped specsync steps (check, ship, new) are annotated on stderr with the chough commands, including on a refused check; the fork advisory prints only on the first successful plan->build of a session; ship-status is never mislabeled as ship; stdout stays SpecSync's bytes.

## Evidence

- Verification commit: `c2ce92e2737b5d41c848dbd1ecfadb3bf562cbbb`
- Base commit: `26da0a7811c37e471dc0c35dbab2a8f0984d2af6`
- Verified by: `specsync check --spec cli`

## From the change's context.md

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

## From the change's design.md

# Design

No visuals or interactions change; the design is the output wording and the two
timing rules.

## #530 — annotate every wrapped-step name in passed-through native output

`teach_wrapped` (`src/change.rs`) keeps the #476 shape — one stderr `Next:` line,
stdout stays SpecSync's bytes — and gains the steps #530 names:

- `specsync change check` -> `check with `chough change check <id>`` (Chough's check
  already runs SpecSync's with `--commit`, so it is the exact chough equivalent of
  the hint's "run specsync change check <id> --commit").
- `specsync change ship` -> `ship with `chough change ship <id> --close-gate
  "<gate>">` — the issue's named equivalent.
- `specsync change new` -> `open the change with `chough change new "<summary>" ...``
  — the audit hint's shape, for any native text Chough passes through that names it.
- `specsync change answer` / `approve` keep their #476 annotations unchanged.

`ship-status` is an unwrapped step with no Chough wrapper (the workflow skill labels
it so); the matcher therefore treats `specsync change ship` as named only when it is
not followed by `-status`, and never invents a `chough change ship-status`.

Two behavior wideners, both driven by the issue's refused-check case:

- The annotation runs on every exit, not only exit 0, so a refused check's
  `... then re-run specsync change check <id>` is annotated too.
- It scans stdout and stderr, because SpecSync prints refusals to stderr.

`wrapped_fix` (`src/ready.rs`) gains the same three rewrites with the same
ship-status-safe matching, so `chough change ready` never recommends a raw
`specsync change check`/`ship`/`new` where a wrapper exists (REQ-cli-076 AC4).

The trailing clause of the annotation line changes from "so the decision is recorded
through Chough's gates" to wording that also covers non-decision steps (check, ship,
open), since "the decision" no longer describes every listed step.

## #532 — the fork advisory prints once per session

Chough holds no fork signal (nothing in the session, the native change or the records
says whether a plan forks), so "only when the plan actually forks" would need a new
convention. The issue's suggestion ("once, when the plan names workers") and the
dispatch's fallback ("once per plan") both accept printing once; this change
implements once per session:

- `teach_worker_report` (`src/stage.rs`) prints the advisory only when the session's
  Timeline holds no earlier entry that entered build (`advance` or `skip` with
  `to == "build"`). The first successful `plan -> build` prints it; a later re-advance
  after `stage back`/`reset` to plan prints nothing.
- Detection reads the Timeline the session already carries — no new record shape, no
  new state, no native read.
- `chough next` at plan keeps printing the seam question (REQ-cli-078 AC1 unchanged);
  the advisory still gates nothing (AC3 unchanged).

REQ-cli-078's body and AC2 change from "every successful `plan -> build` advance" to
"the first successful `plan -> build` advance of the session"; the delta carries the
full new text for the human's approval.

## From the change's testing.md

# Testing

Red-first: each behavior is pinned by a test that fails without the change and passes
with it; the old-input behavior (stdout passthrough bytes, the single-pass advisory,
the existing answer/approve annotations) keeps passing.

Verification commands:

- `cargo test --locked` (unit + integration, including `tests/change.rs`,
  `tests/stages.rs`, `tests/ready.rs`)
- `fledge run fmt`
- `fledge run lint`
- `chough cases run` for the change's cases (added at the test stage, in
  `.chough/cases/cli.hints-and-advisory.cases.toml`)
- `specsync change check fix-530-and-532 --commit` at the verification step

The real paths are tested the way the commands are really called: the annotation tests
run `chough change check` / `chough change status` against the stubbed specsync and
read the stderr the agent sees; the advisory tests run `chough stage advance` and
`chough stage back` and read the stderr of each move.

## Where these lessons go

- `specs/cli/cli.3md`
