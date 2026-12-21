# Troubleshooting a first run

The refusals below are the ones a first-run dogfood hit, quoted from chough
0.6.7 and specsync 6.4.3 (placeholders vary). Most surface before approval
from `chough change ready <id>`, the approval dry run that lists everything
missing and writes nothing; the rest come from `check`, `review`, `ship` and
the evidence command. Each row: what the tool prints, why, and the fix.

| Refusal (abridged) | Cause | Fix |
|---|---|---|
| `semantic delta modules must exactly match affected specs (missing: <module>; extra: none)` / `missing delta file .specsync/changes/<id>/deltas/<module>.md` | The delta file is missing or misnamed | Create `.specsync/changes/<id>/deltas/<module>.md` — the file name must be the module name. `chough change ready` names the exact path and prints the heading grammar. |
| `invalid delta operation heading `## X` — expected one of: ## Added, ## Modified, ## Removed` | A `##` heading that is not an operation (## Context, ## Notes, …) | Use only the three operation headings; move background into the change's `context.md`. |
| `requirement ID `X` must use REQ-<module>-<number>` | The ID's shape is wrong (`GREET-1`, `req-demo-1`, `REQ-demo/1`) | Rename it `REQ-<module>-<number>`, e.g. `REQ-demo-1`. |
| `requirement `REQ-…` must contain a normative SHALL statement` | The requirement is descriptive, not normative | Rewrite it with `SHALL` (or `SHALL NOT`). |
| `requirement `REQ-…` must include Acceptance Criteria` | Acceptance criteria are missing, or shaped as a trailing bold-line summary | Add a nested `#### Acceptance Criteria` heading under the requirement. |
| `artifact is incomplete: <path>` / `<path> is still a TODO placeholder` | A selected artifact still holds its scaffold placeholders | Complete every selected artifact; `plan.md` also needs its Approach, Out of scope, Steps, Risks and Constraints consulted sections. `chough change ready` names each one. |
| `semantic delta for `<module>` changed after approval; …` | The delta was edited after `approve` | Re-run `chough change approve <id>` on the current delta bodies, then `specsync change check <id>`; or restore the approved bodies. |
| `verification evidence is stale for the current tree; re-run change check --commit before review/finalize` | A commit landed after `check` | Re-run `specsync change check <id> --commit`, then `review`, then `ship` — with no commits between the three. |
| `scoped reviewer claim contains unsupported characters; use a stable ASCII identity` | `--reviewer` holds non-ASCII or unstable characters | Pass a stable ASCII reviewer name (1–128 ASCII characters); it is recorded as a claim, not an authenticated identity. |
| `cannot modify/remove missing block `<name>`` | A `## Modified` or `## Removed` names a block that does not resolve in the spec | Prefer Added requirements; a Modified or Removed block must name an existing block, exactly. |
| `no declared module canonically owns this affected path: <path>` | The path is in no spec's `files:` list | Scaffold the spec (`specsync add-spec <module>`) and add the path to its `files:` list. The refusal comes from the approval dry run, not from change creation — that is what makes it a wall. |
| `requirement REQ-… not found in specs/<module>/requirements.md; … not yet materialized` | Evidence (or cases) were recorded before the first `check` materialized the requirement | Run the materializing check first (`chough change check <id> --no-commit`), then record the evidence. The refusal names this fix. |
| `refused:human-identity-unknown: --decided-by <name> names no configured human` | The approver named by `--actor` is in no identity file; the refusal echoes the name under the internal `--decided-by` field | Add them to `.chough/local/identity.toml` (this checkout) or the user file as `[[human]]` with `name`, `aliases` and `specsync_actor`; the refusal prints the shape. |
| `tasks.md contains incomplete tasks: finish the N open tasks …` | The change's `tasks.md` still has `- [ ]` rows | Do the work, mark each `[x]`, re-run `check --commit`. |
| `verification cannot start: no requirement evidence for REQ-…` | The change's `testing.md` has no `## Requirement evidence` table | Add the table with a row per requirement the change adds; the refusal names the file. |
| `Archive `<other>` first. Still open: …` | Another change is still open | Finish and ship it first; one change archives at a time, and batching reviews across changes stales sibling verification. |

## Two gotchas

**Pre-push hooks do not run when the remote hostname does not resolve.** A
first-run dogfood saw the hook never fire, so the checks it carried never
ran. Do not read a quiet push as a passed check: run the repository's checks
directly (for example `fledge run fmt`, `fledge run test`, `fledge run lint`)
and trust their exit codes.

**Drafts have no abandon command.** `specsync change` has no abandon, delete
or discard command (verified against the 6.4.3 command list): a draft created
with the wrong description, spec or paths stays under `.specsync/changes/`.
You can answer the remaining questions, or send an approved change back, but
you cannot throw a draft away — so avoid throwaway changes: check
`chough <command> --help` and `specsync change <command> --help` for the exact
flags before you create anything.
