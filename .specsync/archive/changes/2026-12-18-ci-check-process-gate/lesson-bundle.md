# Lesson bundle: ci-check-process-gate

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Ci check process gate
- **Kind**: Feature
- **Specs**: cli
- **Paths**: src/ci.rs, src/main.rs, tests/ci_check.rs, docs/cli.md, README.md, specs/cli/cli.spec.md, specs/cli/requirements.md, specs/cli/history/ci-check-process-gate.md, changelog.d/2026-12-18-ci-check-process-gate.md
- **Acceptance**: chough ci check enforces session, SpecSync change, and HI criterion ID presence on code/config diffs, passes docs-only diffs, supports explicit --waived-by/--waiver-reason waivers, and emits structured --json output with integration tests and updated CLI docs

## Evidence

- Verification commit: `ad3d8a7b1749352ed37d213d9f2203d2f14273c3`
- Base commit: `d7d2e5d6ff2c0d478f37af44da8b793696ef3e52`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

CorvidLabs/jackdaw#368 requests a reusable CI process gate in Chough (`chough ci check`) so repositories adopting Chough, SpecSync, and HI can verify on pull requests that code/config changes carry a Chough session, a SpecSync change (when `.specsync/` exists), and at least one cited existing HI criterion ID (when `hi/` or `INTENT.md` exists), while allowing docs-only PRs and explicit CI waivers.

## From the change's design.md

# Design

`chough ci check` is a read-only CLI subcommand under a new `ci` command group:

- `--base <REF>`: base git ref to diff against (defaults to auto-detected merge-base with `origin/main`, `main`, `origin/master`, or `master`).
- `--code-path <PREFIX>` (repeatable): explicit path prefixes considered product code/config. When omitted, reads `code_paths` / `ignore_paths` from `.chough/policy.toml` if present, and otherwise treats paths outside docs/process directories (`docs/`, `*.md`, `knowledge/`, `changelog.d/`, `.chough/`, `.specsync/`, `hi/`, `specs/`) as code/config.
- `--waived-by <ACTOR>` and `--waiver-reason <TEXT>`: explicit escape hatch; both must be non-empty if either is passed.
- `--json`: prints JSON with `passed`, `mode`, `base`, `touched_code`, `sessions`, `changes`, `hi_ids`, `missing`, and `waiver`.

## From the change's testing.md

# Testing

Integration tests in `tests/ci_check.rs` cover:

- Code-only PR without session/change fails with exit code 1 naming every missing item.
- Docs-only PR passes with `mode: "docs-only"`.
- PR with session + SpecSync change + cited existing HI ID passes (`mode: "verified"`) for both active and archived session/change paths.
- Explicit waiver with `--waived-by` and `--waiver-reason` passes (`mode: "waived"`) and reports the waiver; partial or blank waiver flags fail.
- `--json` output shape matches the documented schema (`passed`, `mode`, `base`, `touched_code`, `sessions`, `changes`, `hi_ids`, `missing`, `waiver`).
- Custom `--code-path` and `.chough/policy.toml` configuration.

Existing suites `tests/cli.rs` and `tests/docs.rs` verify CLI behavior and help/docs parity.

## Requirement evidence

| Requirement | Evidence |
|---|---|
| REQ-cli-082 | `tests/ci_check.rs` (7 integration tests covering code-only failure, docs-only pass, active and archived session/change + HI ID pass, unknown HI ID rejection, waivers, `--code-path`/`.chough/policy.toml`, and `--json`), `tests/cli.rs` (78 tests), `tests/docs.rs` (23 tests), and `src/ci.rs` unit tests |

## Where these lessons go

- `specs/cli/cli.3md`
