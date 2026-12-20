---
change: fix-527-eof-newline-guard
artifact: context
---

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
