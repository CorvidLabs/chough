---
change: fix-530-and-532
artifact: tasks
---

# Tasks

- [x] Red-first tests: passed-through hints naming `specsync change check` / `ship` /
      `new` are annotated on stderr with the chough commands, on exit 0 and on a
      refused step, stdout unchanged; `ship-status` is never annotated as `ship`;
      ready fix lines rewrite check/ship/new and leave `ship-status` alone
      (`tests/change.rs`, `tests/ready.rs`).
- [x] Red-first test: the fork advisory prints on the first successful `plan -> build`
      and not on a later re-advance after going back to plan; the existing single-pass
      tests still pass (`tests/stages.rs`).
- [x] Extend `teach_wrapped` (`src/change.rs`) to annotate check/ship/new with their
      chough equivalents, match `ship` without `ship-status`, and run on every exit
      over stdout and stderr.
- [x] Extend `wrapped_fix` (`src/ready.rs`) to rewrite check/ship/new, leaving
      `ship-status` untouched (`src/ready.rs`).
- [x] Make `teach_worker_report` (`src/stage.rs`) print once per session, reading the
      session's Timeline for an earlier entry into build.
- [x] Delta `deltas/cli.md`: REQ-cli-078 modified (first plan -> build prints; a later
      re-advance prints nothing).
- [x] Changelog fragment `changelog.d/2026-12-19-fix-530-and-532.md`.
- [x] Run `cargo test --locked`, `fledge run fmt`, `fledge run lint` (PATH per
      AGENTS.md) and fix failures.

Post-verification steps (plain text):
- Run `chough change check fix-530-and-532 --commit`, open the review gate, commit the
  source with `.chough/`, run `chough change check fix-530-and-532`, and stop for the
  human's review. This dispatch stops before review/ship.
