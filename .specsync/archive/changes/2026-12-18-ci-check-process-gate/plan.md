---
change: ci-check-process-gate
artifact: plan
---

# Plan

## Approach

Add a new `src/ci.rs` module implementing the `ci` subcommand group with `chough ci check`, wired into `src/main.rs` as a read-only command. Inspect `git diff --name-only <merge-base>..HEAD` (or `<base>..HEAD` when merge-base resolves), classify touched files into code/config vs docs/process paths (supporting repeatable `--code-path` overrides and optional `.chough/policy.toml`), check for touched Chough sessions, touched SpecSync changes (when `.specsync/` exists), and cited existing HI criterion IDs in touched session/change files (when `hi/` or `INTENT.md` exists), and support explicit `--waived-by` + `--waiver-reason` waivers and `--json` output.

## Out of scope

- Calling the GitHub API or verifying GitHub PR labels directly (CI workflows pass `--waived-by` and `--waiver-reason` after verifying the waiver actor).
- Modifying Chough session or SpecSync records (`chough ci check` is strictly read-only).

## Steps

1. Implement `src/ci.rs` and wire `Commands::Ci` into `src/main.rs`.
2. Add comprehensive integration tests in `tests/ci_check.rs`.
3. Update `docs/cli.md`, `README.md`, `specs/cli/cli.spec.md`, and add changelog fragment `changelog.d/2026-12-18-ci-check-process-gate.md`.
4. Run `cargo fmt --check`, `cargo clippy --locked --all-targets -- -D warnings`, and integration tests (`ci_check`, `cli`, `docs`).

## Risks

- Help-sweep and docs-sync tests in `tests/docs.rs` verify `README.md`, `docs/cli.md`, and `chough --help` match exactly; all three must be updated together.
- Repositories with no remote `origin/main` (such as local test repos using `main` or `master`) must fall back cleanly when `--base` is omitted.

## Constraints consulted

- `FLOW-18`: Keep `README.md`, `docs/cli.md`, and `--help` synchronized.
- `DRIVE-1`: Match HI criterion IDs matching `[A-Z][A-Z0-9_-]*-[0-9]+(\.[a-z0-9]+)*` without adding external regex dependencies (`--locked`).
- `specs/cli/cli.spec.md`: Internal `src/` modules expose crate-private (`pub(crate)`) entry points only.
