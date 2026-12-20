---
change: fix-530-and-532
artifact: design
---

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
