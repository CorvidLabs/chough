---
change: ci-check-process-gate
artifact: design
---

# Design

`chough ci check` is a read-only CLI subcommand under a new `ci` command group:

- `--base <REF>`: base git ref to diff against (defaults to auto-detected merge-base with `origin/main`, `main`, `origin/master`, or `master`).
- `--code-path <PREFIX>` (repeatable): explicit path prefixes considered product code/config. When omitted, reads `code_paths` / `ignore_paths` from `.chough/policy.toml` if present, and otherwise treats paths outside docs/process directories (`docs/`, `*.md`, `knowledge/`, `changelog.d/`, `.chough/`, `.specsync/`, `hi/`, `specs/`) as code/config.
- `--waived-by <ACTOR>` and `--waiver-reason <TEXT>`: explicit escape hatch; both must be non-empty if either is passed.
- `--json`: prints JSON with `passed`, `mode`, `base`, `touched_code`, `sessions`, `changes`, `hi_ids`, `missing`, and `waiver`.
