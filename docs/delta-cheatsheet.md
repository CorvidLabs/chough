# The delta cheatsheet

The delta file is where a change says what it does to a module's contract.
SpecSync materializes it into `specs/<module>/requirements.md` at `check`
time; Chough's dry runs validate its shape before approval. One file per
affected spec, at `.specsync/changes/<id>/deltas/<module>.md` — the file name
must be the module name, exactly.

## The skeleton

```markdown
# Delta: <module>

## Added

### REQUIREMENT REQ-<module>-1

The <thing> SHALL <normative statement>.

#### Acceptance Criteria

- observable, checkable outcome
```

Copy it, keep the heading levels, and replace the placeholders. Every rule
below is a refusal the tools print when the shape breaks (verified against
chough 0.6.7 and specsync 6.4.3; [the troubleshooting table](troubleshooting-first-run.md)
has the full table).

## The rules

- **Operation headings are only `## Added`, `## Modified`, `## Removed`.**
  Any other `##` heading is refused: "invalid delta operation heading
  `## Context` — expected one of: ## Added, ## Modified, ## Removed".
  Background and rationale belong in the change's `context.md` artifact, not
  in the delta.
- **Requirement IDs must match `REQ-<module>-<number>`**, for example
  `REQ-demo-1` for module `demo`. Anything else is refused: "requirement ID
  `GREET-1` must use REQ-<module>-<number>".
- **Each requirement must contain a normative `SHALL` statement** (or `SHALL
  NOT`): "requirement `REQ-…` must contain a normative SHALL statement".
  Descriptive wording ("the function returns hello") is not a contract.
- **Each requirement must have a nested `#### Acceptance Criteria`
  heading:** "requirement `REQ-…` must include Acceptance Criteria". The
  nested heading is the shape that counts. A trailing bold-line summary
  (`**Acceptance Criteria (REQ-x):**`) is not the validated shape: SpecSync
  6.4.3's dry run let one through and materialized it verbatim in one test
  run, but it is not the grammar the tools document and a stricter validator
  may refuse it. Use the nested heading.
- **One `.md` per affected spec, named the module name.** A missing or
  misnamed file is refused at the approval dry run: "semantic delta modules
  must exactly match affected specs (missing: <module>; extra: none)".
  `chough change ready <id>` names the exact path and prints the heading
  grammar.
- **Keep `## Modified` for rewriting an existing block only.** The block name
  must resolve exactly; a `## Modified` or `## Removed` naming a block that
  does not exist is refused when the delta is applied: "cannot modify/remove
  missing block `<name>`". If you are unsure whether the block resolves, fold
  the change into an Added requirement instead.
- **`### SPEC SECTION <name>`** under an operation heading edits a named
  section of the spec instead of adding a requirement; the same exact-name
  rule applies to it.
- **Do not edit the delta after approval.** A delta that changed after
  approval makes `check` refuse: "semantic delta for `<module>` changed after
  approval". Re-run `chough change approve <id>` on the current delta bodies,
  then `check` — or restore the approved bodies.
