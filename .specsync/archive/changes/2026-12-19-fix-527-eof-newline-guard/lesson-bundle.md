# Lesson bundle: fix-527-eof-newline-guard

Material for folding this change's lessons into each affected module's lesson file.
Synthesise from what actually happened below; do not restate the change description.

## What this change was

- **Title**: Fix 527 eof newline guard
- **Kind**: BugFix
- **Paths**: tests/native.rs, .chough/cases/cli.fix-527-eof-newline.cases.toml, changelog.d/2026-12-19-fix-527.md
- **Acceptance**: tests/native.rs::the_eof_newline_contract_holds_for_the_specsync_under_test passes against the pinned SpecSync and pins the EOF contract of the materialized specs/<module>/requirements.md: exactly one trailing newline at SpecSync 6.4.4 and above, and the trailing blank line asserted as expected-behavior-per-pin below it (#527)

## Evidence

- Verification commit: `fb468cbd868499e9b601e6a691cdbd2d16499d42`
- Base commit: `49def17d00f250ec05b0593488eadaa4915d475f`
- Verified by: `specsync check --spec cli`

## From the change's context.md

# Context

<!-- What led here: the problem, and how it was noticed. -->

chough #527 (reported by Kyntrin): the `specs/<module>/requirements.md` that
`change check` materializes from an approved `## ADDED` delta ended in a blank
line (`\n\n`), so `chough change check <id>` committed a file that fails
`git diff --check` with "new blank line at EOF" and the closeout needed a
follow-up commit. Reproduced with SpecSync 6.4.3 on the `examples/shipping`
sample: `specsync change check free-shipping-at-the-threshold` (exit 0)
materializes `REQ-shipping-002` and `specs/shipping/requirements.md` ends
`0a 0a`; `git diff --check` reports the blank line.

The root cause is SpecSync's writer, fixed upstream by spec-sync #1181/#1188,
released in 6.4.4-rc.1. Chough's part per the issue is a regression guard.
Chough's CI pins SpecSync 6.4.0 (`.github/workflows/ci.yml`, read by
`tools/linux/pins.sh` and compared by `tools/toolchain.sh`), below the fix, so
the guard asserts the trailing blank line as expected-behavior-per-pin and
stays green on the pin; at SpecSync 6.4.4 and above it enforces exactly one
trailing newline. The pin bump to 6.4.4 or above belongs to the release that
carries the fix.

<!-- What a session picking this up mid-flight needs to know: constraints,
     prior attempts, anything already ruled out. -->

Ruled out: chough-side normalization of the materialized file. The issue
offered it as a stopgap "until that lands", but the root cause is fixed
upstream and the dispatch scoped chough's part to the guard only, so no
product code changes here.

This change is `no_spec_change` (rationale: regression guard for REQ-cli-057
behavior fixed upstream in spec-sync 6.4.4; no chough contract change): the
guard pins behavior the cli contract already describes, test-only plus a
changelog fragment. A first attempt was created with `--spec cli`; SpecSync
6.4.3 has no post-creation no-spec-change path (`--no-spec-change` is
change-new-only, `no_spec_change` is not an interview question) and
`chough change ready` exited 1 demanding a cli delta, so per orchestrator
decision (a) (hc t1x6 dispatch, 2026-12-19, recorded as a draft-discarded
completed entry in the session) that draft workspace was removed and this
change recreated without `--spec`.

The guard, its case definition and the changelog fragment are already committed
on branch `fix/527-eof-newline-guard` (commit 49def17d); this change declares
those three paths to cover them. The native verification for this change runs
no project commands, so test evidence is recorded with `chough cases run` /
`chough evidence add`, not by the check.

## From the change's testing.md

# Testing

## Requirement Evidence

- `REQ-cli-057`: `tests/native.rs::the_eof_newline_contract_holds_for_the_specsync_under_test` runs the real `specsync change check` on the `examples/shipping` sample (no stubs, skipped only when SpecSync is off PATH, the file's existing pattern) and asserts the EOF contract of the materialized `specs/shipping/requirements.md`: exactly one trailing newline at SpecSync 6.4.4 and above, and the known trailing blank line asserted as expected-behavior-per-pin below it, naming the CI pin (6.4.0) for the bump. The change is `no_spec_change`, so this evidence links the existing REQ-cli-057 behavior the guard pins; no requirement text changes.

## Runs

- `cargo test --locked --test native the_eof_newline_contract_holds_for_the_specsync_under_test`: ok, exit 0; with `--nocapture` the per-pin branch prints "expected-behavior-per-pin: SpecSync 6.4.3 below 6.4.4 materializes the trailing blank line (#527, spec-sync #1181/#1188); the CI pin is 6.4.0."
- `cargo test --locked` (full suite): 1153 passed, 0 failed, 1 ignored, exit 0.
- `fledge run fmt`, `fledge run lint`: exit 0.
- `chough cases check`: valid, exit 0. `chough doctor --leaks`: exit 0.

## Where these lessons go

This change declared no affected specs, so there is no module context to fold into.
