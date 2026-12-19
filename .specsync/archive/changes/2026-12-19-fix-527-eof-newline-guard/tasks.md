---
change: fix-527-eof-newline-guard
artifact: tasks
---

# Tasks

- [x] Reproduce #527 with SpecSync 6.4.3 on the shipping sample: `change check` materializes `specs/shipping/requirements.md` ending `0a 0a`; `git diff --check` reports "new blank line at EOF".
- [x] Add the regression guard `tests/native.rs::the_eof_newline_contract_holds_for_the_specsync_under_test`: real-specsync test, gated on the installed SpecSync version — exactly one trailing newline at 6.4.4 and above, expected-behavior-per-pin blank line below it, naming the CI pin.
- [x] Add the case definition `.chough/cases/cli.fix-527-eof-newline.cases.toml` (TC-cli-materialized-requirements-eof-newline-contract, REQ-cli-057, DRIVE-20).
- [x] Add the changelog fragment `changelog.d/2026-12-19-fix-527.md` noting the root-cause fix (spec-sync #1181/#1188, 6.4.4-rc.1) and the pin bump.
- [x] Run the checks: `cargo test --locked` (1153 passed, 0 failed), `fledge run fmt`, `fledge run lint`, `chough cases check`, `chough doctor --leaks` — all exit 0.
- [x] Discard the first draft (created with `--spec cli`, no post-creation no-spec-change path) per orchestrator decision (a), recorded as a draft-discarded completed entry in the session, and recreate this change as `no_spec_change`.

Definition approval is the orchestrator's to record (actor 0xLeif, Leif's citation chain); the agent does not record it.

After the approval: `chough change check fix-527-eof-newline-guard --commit`, commit the native records, push the branch. Review and merge are human steps. Raising the CI SpecSync pin to 6.4.4 or above belongs to the release that carries the fix.
